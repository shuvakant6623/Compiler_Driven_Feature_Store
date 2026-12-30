use async_trait::async_trait;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::models::{
    DataSource, Entity, Feature, FeatureDefinition, FeatureGroup, FeatureType, Project,
};
use crate::error::FeatureStoreError;
use crate::registry::traits::{
    DataSourceRepository, EntityRepository, FeatureDefinitionRepository, FeatureGroupRepository,
    FeatureRepository, ProjectRepository,
};

#[derive(Debug, sqlx::FromRow)]
struct FeatureRow {
    id: Uuid,
    name: String,
    project_id: Uuid,
    source_id: Uuid,
    entity_id: Uuid,
    data_type: String,
}

impl TryFrom<FeatureRow> for Feature {
    type Error = FeatureStoreError;

    fn try_from(row: FeatureRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            name: row.name,
            project_id: row.project_id,
            source_id: row.source_id,
            entity_id: row.entity_id,
            data_type: parse_feature_type(row.data_type)?,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct FeatureDefinitionRow {
    id: Uuid,
    feature_id: Uuid,
    version: i32,
    data_type: String,
    definition: serde_json::Value,
    definition_hash: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl TryFrom<FeatureDefinitionRow> for FeatureDefinition {
    type Error = FeatureStoreError;

    fn try_from(row: FeatureDefinitionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            feature_id: row.feature_id,
            version: row.version,
            data_type: parse_feature_type(row.data_type)?,
            definition: row.definition,
            definition_hash: row.definition_hash,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct FeatureGroupRow {
    id: Uuid,
    project_id: Uuid,
    name: String,
    entity_id: Uuid,
    data_source_id: Uuid,
    event_time: chrono::DateTime<chrono::Utc>,
    description: Option<String>,
}

fn parse_feature_type(value: String) -> Result<FeatureType, FeatureStoreError> {
    value.parse::<FeatureType>().map_err(|error| {
        FeatureStoreError::Database(sqlx::Error::Decode(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            error,
        ))))
    })
}

async fn load_feature_group(
    pool: &PgPool,
    row: FeatureGroupRow,
) -> Result<FeatureGroup, FeatureStoreError> {
    let feature_rows = sqlx::query_as::<_, FeatureRow>(
        r#"
        SELECT
            f.id,
            f.name,
            f.project_id,
            f.source_id,
            f.entity_id,
            f.data_type
        FROM features f
        INNER JOIN feature_group_features fgf
            ON fgf.feature_id = f.id
        WHERE fgf.feature_group_id = $1
        ORDER BY f.name ASC
        "#,
    )
    .bind(row.id)
    .fetch_all(pool)
    .await?;

    let associated_features = feature_rows
        .into_iter()
        .map(Feature::try_from)
        .collect::<Result<Vec<_>, _>>()?;

    let feature_ids = associated_features
        .iter()
        .map(|feature| feature.id)
        .collect();

    Ok(FeatureGroup {
        id: row.id,
        project_id: row.project_id,
        name: row.name,
        entity_id: row.entity_id,
        data_source_id: row.data_source_id,
        event_time: row.event_time,
        description: row.description,
        associated_features,
        feature_ids,
    })
}

// PROJECT REPOSITORY

pub struct ProjectPostgresRepository {
    pool: PgPool,
}

impl ProjectPostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProjectRepository for ProjectPostgresRepository {
    async fn create(&self, project: &Project) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO projects (id, name, description, created_at)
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

    async fn get_by_id(&self, id: Uuid) -> Result<Option<Project>, FeatureStoreError> {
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

    async fn delete(&self, id: Uuid) -> Result<bool, FeatureStoreError> {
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

// ENTITY REPOSITORY

pub struct EntityPostgresRepository {
    pool: PgPool,
}

impl EntityPostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EntityRepository for EntityPostgresRepository {
    async fn create(&self, entity: &Entity) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO entities (
                id, project_id, name, join_key, description
            )
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(entity.id)
        .bind(entity.project_id)
        .bind(&entity.name)
        .bind(&entity.join_key)
        .bind(&entity.description)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<Entity>, FeatureStoreError> {
        let entity = sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, project_id, name, join_key, description
            FROM entities
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(entity)
    }

    async fn list(&self, project_id: Uuid) -> Result<Vec<Entity>, FeatureStoreError> {
        let entities = sqlx::query_as::<_, Entity>(
            r#"
            SELECT id, project_id, name, join_key, description
            FROM entities
            WHERE project_id = $1
            ORDER BY name ASC
            "#,
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(entities)
    }

    async fn delete(&self, id: Uuid, project_id: Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM entities
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

// DATA SOURCE REPOSITORY

pub struct DataSourcePostgresRepository {
    pool: PgPool,
}

impl DataSourcePostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DataSourceRepository for DataSourcePostgresRepository {
    async fn create(&self, data_source: &DataSource) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO data_sources (
                id,
                project_id,
                name,
                source_type,
                timestamp_column,
                location,
                description
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(data_source.id)
        .bind(data_source.project_id)
        .bind(&data_source.name)
        .bind(&data_source.source_type)
        .bind(&data_source.timestamp_column)
        .bind(&data_source.location)
        .bind(&data_source.description)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<DataSource>, FeatureStoreError> {
        let data_source = sqlx::query_as::<_, DataSource>(
            r#"
            SELECT
                id,
                project_id,
                name,
                source_type,
                timestamp_column,
                location,
                description
            FROM data_sources
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(data_source)
    }

    async fn list_by_project(
        &self,
        project_id: Uuid,
    ) -> Result<Vec<DataSource>, FeatureStoreError> {
        let data_sources = sqlx::query_as::<_, DataSource>(
            r#"
            SELECT
                id,
                project_id,
                name,
                source_type,
                timestamp_column,
                location,
                description
            FROM data_sources
            WHERE project_id = $1
            ORDER BY name ASC
            "#,
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(data_sources)
    }

    async fn delete(&self, id: Uuid, project_id: Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM data_sources
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

// FEATURE REPOSITORY

pub struct FeaturePostgresRepository {
    pool: PgPool,
}

impl FeaturePostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl FeatureRepository for FeaturePostgresRepository {
    async fn create(&self, feature: &Feature) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO features (
                id,
                name,
                project_id,
                source_id,
                entity_id,
                data_type
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(feature.id)
        .bind(&feature.name)
        .bind(feature.project_id)
        .bind(feature.source_id)
        .bind(feature.entity_id)
        .bind(feature.data_type.as_str())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<Feature>, FeatureStoreError> {
        let row = sqlx::query_as::<_, FeatureRow>(
            r#"
            SELECT
                id,
                name,
                project_id,
                source_id,
                entity_id,
                data_type
            FROM features
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(Feature::try_from).transpose()
    }

    async fn list(&self, project_id: Uuid) -> Result<Vec<Feature>, FeatureStoreError> {
        let rows = sqlx::query_as::<_, FeatureRow>(
            r#"
            SELECT
                id,
                name,
                project_id,
                source_id,
                entity_id,
                data_type
            FROM features
            WHERE project_id = $1
            ORDER BY name ASC
            "#,
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(Feature::try_from).collect()
    }

    async fn delete(&self, id: Uuid, project_id: Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM features
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

// FEATURE DEFINITION REPOSITORY

pub struct FeatureDefinitionPostgresRepository {
    pool: PgPool,
}

impl FeatureDefinitionPostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl FeatureDefinitionRepository for FeatureDefinitionPostgresRepository {
    async fn create(
        &self,
        feature_definition: &FeatureDefinition,
    ) -> Result<(), FeatureStoreError> {
        sqlx::query(
            r#"
            INSERT INTO feature_definitions (
                id,
                feature_id,
                version,
                data_type,
                definition,
                definition_hash,
                created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(feature_definition.id)
        .bind(feature_definition.feature_id)
        .bind(feature_definition.version)
        .bind(feature_definition.data_type.as_str())
        .bind(&feature_definition.definition)
        .bind(&feature_definition.definition_hash)
        .bind(feature_definition.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_by_id(
        &self,
        id: Uuid,
        feature_id: Uuid,
    ) -> Result<Option<FeatureDefinition>, FeatureStoreError> {
        let row = sqlx::query_as::<_, FeatureDefinitionRow>(
            r#"
            SELECT
                id,
                feature_id,
                version,
                data_type,
                definition,
                definition_hash,
                created_at
            FROM feature_definitions
            WHERE id = $1 AND feature_id = $2
            "#,
        )
        .bind(id)
        .bind(feature_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(FeatureDefinition::try_from).transpose()
    }

    async fn list_by_feature(
        &self,
        feature_id: Uuid,
    ) -> Result<Vec<FeatureDefinition>, FeatureStoreError> {
        let rows = sqlx::query_as::<_, FeatureDefinitionRow>(
            r#"
            SELECT
                id,
                feature_id,
                version,
                data_type,
                definition,
                definition_hash,
                created_at
            FROM feature_definitions
            WHERE feature_id = $1
            ORDER BY version DESC
            "#,
        )
        .bind(feature_id)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(FeatureDefinition::try_from).collect()
    }

    async fn delete(&self, id: Uuid, feature_id: Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM feature_definitions
            WHERE id = $1 AND feature_id = $2
            "#,
        )
        .bind(id)
        .bind(feature_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

// FEATURE GROUP REPOSITORY

pub struct FeatureGroupPostgresRepository {
    pool: PgPool,
}

impl FeatureGroupPostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl FeatureGroupRepository for FeatureGroupPostgresRepository {
    async fn create(&self, feature_group: &FeatureGroup) -> Result<(), FeatureStoreError> {
        let mut transaction = self.pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO feature_groups (
                id,
                project_id,
                name,
                entity_id,
                data_source_id,
                event_time,
                description
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(feature_group.id)
        .bind(feature_group.project_id)
        .bind(&feature_group.name)
        .bind(feature_group.entity_id)
        .bind(feature_group.data_source_id)
        .bind(feature_group.event_time)
        .bind(&feature_group.description)
        .execute(&mut *transaction)
        .await?;

        let mut feature_ids = feature_group.feature_ids.clone();

        for feature in &feature_group.associated_features {
            if !feature_ids.contains(&feature.id) {
                feature_ids.push(feature.id);
            }
        }

        for feature_id in feature_ids {
            sqlx::query(
                r#"
                INSERT INTO feature_group_features (
                    feature_group_id,
                    feature_id
                )
                VALUES ($1, $2)
                "#,
            )
            .bind(feature_group.id)
            .bind(feature_id)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;

        Ok(())
    }

    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<FeatureGroup>, FeatureStoreError> {
        let row = sqlx::query_as::<_, FeatureGroupRow>(
            r#"
            SELECT
                id,
                project_id,
                name,
                entity_id,
                data_source_id,
                event_time,
                description
            FROM feature_groups
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(load_feature_group(&self.pool, row).await?)),
            None => Ok(None),
        }
    }

    async fn list(&self, project_id: Uuid) -> Result<Vec<FeatureGroup>, FeatureStoreError> {
        let rows = sqlx::query_as::<_, FeatureGroupRow>(
            r#"
            SELECT
                id,
                project_id,
                name,
                entity_id,
                data_source_id,
                event_time,
                description
            FROM feature_groups
            WHERE project_id = $1
            ORDER BY name ASC
            "#,
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await?;

        let mut feature_groups = Vec::with_capacity(rows.len());

        for row in rows {
            feature_groups.push(load_feature_group(&self.pool, row).await?);
        }

        Ok(feature_groups)
    }

    async fn delete(&self, id: Uuid, project_id: Uuid) -> Result<bool, FeatureStoreError> {
        let result = sqlx::query(
            r#"
            DELETE FROM feature_groups
            WHERE id = $1 AND project_id = $2
            "#,
        )
        .bind(id)
        .bind(project_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
