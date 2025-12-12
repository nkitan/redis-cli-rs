mod config;
use crate::config::Settings;
use redis::{AsyncCommands, Client};
use rustyline::error::ReadlineError;
use rustyline::history::DefaultHistory;
use rustyline::Editor;
use tokio::sync::oneshot; // Import oneshot
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> rustyline::Result<()> {
    let settings = Settings::new().expect("Failed to load settings.");

    // Connect to Redis
    let client = Client::open(settings.redis_url.as_str()).map_err(|_| ReadlineError::Eof)?;
    let mut con = client
        .get_multiplexed_async_connection()
        .await
        .map_err(|_| ReadlineError::Eof)?;

    let history_path = "/tmp/.redis_cli_history";

    // Create a channel to send commands AND a return signal channel
    // Type is: (Command String, Signal Sender)
    let (tx_cmd, mut rx_cmd) = tokio::sync::mpsc::channel::<(String, oneshot::Sender<()>)>(100);

    let cancel_token = CancellationToken::new();
    let cloned_token = cancel_token.clone();

    // Spawn a blocking task for rustyline operations
    let rustyline_task = tokio::task::spawn_blocking(move || {
        let mut rl = Editor::<(), DefaultHistory>::new()?;

        if rl.load_history(history_path).is_err() {
            println!("No previous history.");
        }

        loop {
            // Check for cancellation
            if cloned_token.is_cancelled() {
                break;
            }

            let readline = rl.readline(">> ");
            match readline {
                Ok(line) => {
                    let trimmed_line = line.trim();
                    if trimmed_line.is_empty() {
                        continue; 
                    }

                    if trimmed_line == "/clear" {
                        rl.clear_screen()?;
                        continue;
                    }

                    let _ = rl.add_history_entry(line.as_str());

                    // Create a generic "Ack" channel
                    let (ack_tx, ack_rx) = oneshot::channel();

                    // Send the line AND the ack sender to the async task
                    if tx_cmd.blocking_send((line, ack_tx)).is_err() {
                        break;
                    }

                    // BLOCK here until the main task says it's done printing.
                    // If recv() returns an error, it means the main task dropped the sender (likely quit),
                    // so we should break the loop.
                    if ack_rx.blocking_recv().is_err() {
                        break;
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    println!("CTRL-C");
                    break;
                }
                Err(ReadlineError::Eof) => {
                    println!("CTRL-D");
                    break;
                }
                Err(err) => {
                    eprintln!("Error reading line: {:?}", err);
                    break;
                }
            }
        }
        rl.save_history(history_path).map_err(|_| ReadlineError::Eof)
    });

    println!("Connected to {}", settings.redis_url);
    println!("Redis CLI (type 'quit' to exit)");

    // Main async loop
    while let Some((command, ack)) = rx_cmd.recv().await {
        // Handle Quit
        if command.trim().eq_ignore_ascii_case("quit") {
            cancel_token.cancel();
            // We do NOT send the ack here. We drop it.
            // This causes the Rustyline task's blocking_recv() to error out,
            // breaking its loop immediately without printing a new prompt.
            break;
        }

        // Split the command into parts
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            let _ = ack.send(()); // Just signal done
            continue;
        }

        // Execute the command
        let result: redis::RedisResult<redis::Value> = match parts[0].to_uppercase().as_str() {
            "HELP" => {
                println!("Available Commands:");
                println!("  GET <key>             Get the value of a key");
                println!("  SET <key> <value>     Set the value of a key");
                println!("  DEL <key> [key...]    Delete one or more keys");
                println!("  QUIT                  Exit the CLI");
                println!("  /clear                Clear the screen");
                println!("  <any command>         Pass any raw command to Redis (e.g., KEYS *, INCR count)");
                
                // Return a dummy Nil so the result handling logic below is happy
                Ok(redis::Value::Nil) 
            }
            "GET" if parts.len() == 2 => con.get(parts[1]).await,
            "SET" if parts.len() >= 3 => {
                let key = parts[1];
                let value_parts = &parts[2..];
                let value = value_parts.join(" ");
                con.set(key, value).await
            }
            "DEL" if parts.len() >= 2 => {
                let keys = &parts[1..];
                con.del(keys).await
            }
            _ => {
                let mut cmd = redis::cmd(parts[0]);
                for &arg in parts[1..].iter() {
                    cmd.arg(arg);
                }
                cmd.query_async(&mut con).await
            }
        };

        match result {
            Ok(value) => match value {
                redis::Value::Nil => println!("(nil)"),
                redis::Value::Int(i) => println!("(integer) {i}"),
                redis::Value::BulkString(data) => {
                    let s = String::from_utf8_lossy(&data);
                    println!("\"{s}\"");
                }
                redis::Value::Array(vec_value) => {
                    for (i, val) in vec_value.iter().enumerate() {
                        match val {
                            redis::Value::BulkString(data) => {
                                let s = String::from_utf8_lossy(data);
                                println!("{}. \"{s}\"", i + 1);
                            }
                            _ => println!("{}. {:?}", i + 1, val),
                        }
                    }
                }
                _ => println!("{:?}", value),
            },
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        }

        // Signal Rustyline that we are done printing
        let _ = ack.send(());
    }

    // Wait for the rustyline task to finish
    let _ = rustyline_task.await;
    Ok(())
}
