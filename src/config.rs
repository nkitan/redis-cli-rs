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

#[cfg(test)]
mod tests {
    use super::Settings;

    // The config.toml checked into the repo provides a default redis_url;
    // an environment variable must take precedence over it. This is the
    // only test that touches the environment, so it cannot race others.
    #[test]
    fn env_var_overrides_file_config() {
        // SAFETY: this is the only test that touches the environment.
        unsafe {
            std::env::set_var("REDIS_CLI__REDIS_URL", "redis://127.0.0.1:6390/");
        }
        let settings = Settings::new().expect("settings should load");
        unsafe {
            std::env::remove_var("REDIS_CLI__REDIS_URL");
        }
        assert_eq!(settings.redis_url, "redis://127.0.0.1:6390/");
    }
}
