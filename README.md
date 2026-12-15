# Rust Redis CLI

A lightweight, asynchronous, and interactive Command Line Interface (CLI) for Redis, written in Rust.

This tool provides a REPL (Read-Eval-Print Loop) environment to interact with a Redis server. It features persistent command history, configurable connection settings, and a clean interface that handles asynchronous command execution without output race conditions.

## Features

* **Interactive Shell:** Built with `rustyline` for a robust input experience (arrow keys navigation, history search).
* **Asynchronous Core:** Powered by `tokio` and `redis-rs` to handle commands non-blocking.
* **Command History:** Saves your command history to `/tmp/.redis_cli_history` so it persists between sessions.
* **Flexible Configuration:** Supports `config.toml`, `config.json`, and Environment variables.
* **Clean Output:** Implements task synchronization to ensure prompt and output never overlap.

## Prerequisites

* **Rust:** You need the stable Rust toolchain installed. [Get Rust](https://www.rust-lang.org/tools/install).
* **Redis:** A reachable Redis instance.

## Installation & Running

1.  **Clone the repository:**
    ```bash
    git clone <your-repo-url>
    cd <your-repo-folder>
    ```

2.  **Run with Cargo:**
    ```bash
    cargo run
    ```

3.  **Build Release Binary:**
    ```bash
    cargo build --release
    ./target/release/redis-cli
    ```

## Configuration

The application uses the `config` crate to load settings. It prioritizes sources in the following order:

1.  Environment Variables
2.  `config.json`
3.  `config.toml`

### 1. File Configuration
Create a `config.toml` in the root directory:

```toml
# config.toml
redis_url = "redis://127.0.0.1:6379/"
````

### 2\. Environment Variables

You can override settings using environment variables prefixed with `REDIS_CLI__` (double underscore).

```bash
# Example: Connect to a specific host
export REDIS_CLI__REDIS_URL="redis://user:password@redis.podlab.swj:6379/"
cargo run
```

## Usage

Once the shell is running (`>>`), you can type Redis commands.

### Basic Commands

```bash
>> SET mykey "Hello World"
(nil)

>> GET mykey
"Hello World"

>> DEL mykey
(integer) 1
```

### Internal Commands

  * `HELP`: Displays the list of available commands.
  * `QUIT` (or `CTRL-D`): Exits the application properly.
  * `/clear`: Clears the terminal screen.

### Raw Commands

The CLI is designed to pass unknown commands directly to Redis. This means you can use almost any Redis command supported by the server, even if not explicitly hardcoded in the Rust match arm.

```bash
>> KEYS *
1. "key1"
2. "key2"

>> INCR counter
(integer) 1
```

## Architecture

This project uses a split-task architecture to handle blocking user input and async network requests simultaneously:

1.  **Rustyline Task (Blocking):** A dedicated thread handles user input. It pauses execution after sending a command to wait for an acknowledgement.
2.  **Main Task (Async):** The Tokio runtime handles the Redis connection. It receives commands, awaits the Redis response, prints the result, and then signals the Rustyline task to resume.

**Synchronization:**
To prevent the prompt (`>>`) from printing before the result arrives, a `tokio::sync::oneshot` channel is passed with every command. The input loop blocks on this channel until the main loop drops the sender or sends a signal.

## Dependencies

  * `redis`: Redis client library.
  * `rustyline`: Readline implementation for Rust.
  * `tokio`: Asynchronous runtime.
  * `config` & `serde`: Configuration management.
  * `tokio-util`: Utilities for cancellation tokens.

<!-- end list -->

## License

MIT — see [LICENSE](LICENSE).
