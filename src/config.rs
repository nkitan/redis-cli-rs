use serde::Deserialize;
use config::{Config, ConfigError, File};

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub redis_url: String,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let builder = Config::builder()
            .add_source(File::with_name("config.toml").required(false))
            .add_source(File::with_name("config.json").required(false))
            .add_source(
                config::Environment::with_prefix("REDIS_CLI")
                    .separator("__")
            );

        builder.build()?.try_deserialize()
    }
}
