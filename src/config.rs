use std::env;

use anyhow::{Context, Result};
use tokio_postgres::Config;

pub fn postgres_config() -> Result<Config> {
    postgres_config_from_env(|name| env::var(name).ok())
}

fn postgres_config_from_env(mut get_env: impl FnMut(&str) -> Option<String>) -> Result<Config> {
    let mut config = Config::new();
    config
        .host(&get_env("PGHOST").unwrap_or_else(|| "localhost".to_owned()))
        .user(&get_env("PGUSER").unwrap_or_else(|| "myuser".to_owned()))
        .dbname(&get_env("PGDATABASE").unwrap_or_else(|| "mydb".to_owned()))
        .password(get_env("PGPASSWORD").context("PGPASSWORD must be set")?);

    if let Some(port) = get_env("PGPORT") {
        config.port(
            port.parse::<u16>()
                .context("PGPORT must be a valid port number")?,
        );
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(values: &'a [(&'a str, &'a str)]) -> impl FnMut(&str) -> Option<String> + 'a {
        move |name| {
            values
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn uses_default_connection_settings() {
        let config = postgres_config_from_env(env(&[("PGPASSWORD", "secret")])).unwrap();
        assert_eq!(config.get_hosts().len(), 1);
        assert_eq!(config.get_user(), Some("myuser"));
        assert_eq!(config.get_dbname(), Some("mydb"));
    }

    #[test]
    fn rejects_missing_password() {
        let error = postgres_config_from_env(env(&[])).unwrap_err();
        assert_eq!(error.to_string(), "PGPASSWORD must be set");
    }

    #[test]
    fn rejects_invalid_port() {
        let error =
            postgres_config_from_env(env(&[("PGPASSWORD", "secret"), ("PGPORT", "not-a-port")]))
                .unwrap_err();
        assert_eq!(error.to_string(), "PGPORT must be a valid port number");
    }
}
