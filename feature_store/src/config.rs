use crate::error::FeatureStoreError;

pub struct AppConfig {
    pub database_url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_secs: u64,
    pub max_lifetime_secs: u64,
    pub idle_timeout_secs: u64,
}

impl AppConfig {
    pub fn load() -> Result<Self, FeatureStoreError> {
        dotenvy::dotenv().ok();

        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| FeatureStoreError::Config("DATABASE_URL must be set".to_string()))?;

        let max_connections = Self::read_u32("DB_MAX_CONNECTIONS", 10)?;

        let min_connections = Self::read_u32("DB_MIN_CONNECTIONS", 1)?;

        let acquire_timeout_secs = Self::read_u64("DB_ACQUIRE_TIMEOUT_SECS", 30)?;

        let max_lifetime_secs = Self::read_u64("DB_MAX_LIFETIME_SECS", 1800)?;

        let idle_timeout_secs = Self::read_u64("DB_IDLE_TIMEOUT_SECS", 600)?;

        let config = Self {
            database_url,
            max_connections,
            min_connections,
            acquire_timeout_secs,
            max_lifetime_secs,
            idle_timeout_secs,
        };

        config.validate()?;

        Ok(config)
    }

    fn validate(&self) -> Result<(), FeatureStoreError> {
        if self.database_url.trim().is_empty() {
            return Err(FeatureStoreError::Config(
                "DATABASE_URL cannot be empty".to_string(),
            ));
        }

        if self.max_connections == 0 {
            return Err(FeatureStoreError::Config(
                "Maximum connections must be greater than zero".to_string(),
            ));
        }

        if self.min_connections > self.max_connections {
            return Err(FeatureStoreError::Config(
                "Minimum connections cannot exceed maximum connections".to_string(),
            ));
        }

        if self.acquire_timeout_secs == 0 {
            return Err(FeatureStoreError::Config(
                "Acquire timeout must be greater than zero".to_string(),
            ));
        }

        if self.max_lifetime_secs == 0 {
            return Err(FeatureStoreError::Config(
                "Maximum lifetime must be greater than zero".to_string(),
            ));
        }

        if self.idle_timeout_secs == 0 {
            return Err(FeatureStoreError::Config(
                "Idle timeout must be greater than zero".to_string(),
            ));
        }

        Ok(())
    }

    fn read_u32(key: &str, default: u32) -> Result<u32, FeatureStoreError> {
        match std::env::var(key) {
            Ok(value) => value.trim().parse::<u32>().map_err(|_| {
                FeatureStoreError::Config(format!("{key} must be a valid unsigned 32-bit integer"))
            }),

            Err(std::env::VarError::NotPresent) => Ok(default),

            Err(std::env::VarError::NotUnicode(_)) => Err(FeatureStoreError::Config(format!(
                "Environment variable {key} is not valid Unicode"
            ))),
        }
    }

    fn read_u64(key: &str, default: u64) -> Result<u64, FeatureStoreError> {
        match std::env::var(key) {
            Ok(value) => value.trim().parse::<u64>().map_err(|_| {
                FeatureStoreError::Config(format!("{key} must be a valid unsigned 64-bit integer"))
            }),

            Err(std::env::VarError::NotPresent) => Ok(default),

            Err(std::env::VarError::NotUnicode(_)) => Err(FeatureStoreError::Config(format!(
                "Environment variable {key} is not valid Unicode"
            ))),
        }
    }
}
