use sqlx::{migrate::Migrator, PgPool};

use crate::error::FeatureStoreError;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub async fn run_migrations(
    pool: &PgPool
) -> Result<(), FeatureStoreError> {
    MIGRATOR.run(pool).await?;

    Ok(())
}