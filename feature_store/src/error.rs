use thiserror::Error;

#[derive(Debug, Error)]
pub enum FeatureStoreError {
    #[error("Configuration Error: {0}")]
    Config(String),

    #[error("Validation Error: {0}")]
    Validation(String),

    #[error("{resource_type} with{resource_id} not found.")]
    NotFound {
        resource_type: String,
        resource_id: String,
    },

    #[error("Confict Error: {0}")]
    Conflict(String),

    #[error("Database Error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Serialization Error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Migration Error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    
} 

pub type Result<T> = std::result::Result<T, FeatureStoreError>;
