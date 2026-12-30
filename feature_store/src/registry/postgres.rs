use sqlx::PgPool;
use async_trait::async_trait;

use crate::error::FeatureStoreError;
use crate::domain::models::Project;
use crate::registry::traits::ProjectRepository;

pub struct ProjectPostgresRepository {
    pool: PgPool,
}

impl ProjectPostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool}
    }
}

#[async_trait]
impl ProjectRepository for ProjectPostgresRepository {
    async fn create(&self, project: &Project) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO projects (id, name, description, created_at"
            VALUES ($1, $2, $3, $4)
            "#,
        )
        .bind(project.id)
        .bind(&project.name)
        .bind(&project.description)
        .bind(project.created_at)
        .execute(&self.pool)
        .await?;

    Ok(())
    }

    async fn get_by_id (
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<Project>, FeatureStoreError> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            SELECT id, name, description, created_at
            FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

    Ok(project)
    }

    async fn list(&self) -> Result<Vec<Project>, FeatureStoreError> {
        let projects = sqlx::query_as::<_, Project>(
            r#"
            SELECT id, name, description, created_at
            FROM projects
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

    Ok(projects)
    }

    async fn delete(&self, id: uuid::Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

    Ok(result.rows_affected() > 0)
    }
}