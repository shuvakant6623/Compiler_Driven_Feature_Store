use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DataSource {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub source_type: String,
    pub timestamp_column: Option<String>,
    pub location: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct FeatureGroup {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub entity_id: Uuid,
    pub data_source_id: Uuid,
    pub event_time: DateTime<Utc>,
    pub description: Option<String>,
    pub associated_features: Vec<Feature>,
    pub feature_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Feature {
    pub id: Uuid,
    pub name: String,
    pub project_id: Uuid,
    pub source_id: Uuid,
    pub entity_id: Uuid,
    pub data_type: FeatureType,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Entity {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub join_key: Vec<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct FeatureDefinition {
    id: Uuid,
    feature_id: Uuid,
    version: u32,
    data_type: FeatureType,
    definition: Value,
    definition_hash: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum FeatureType {
    Int64,
    Float64,
    String,
    Boolean,
    Timestamp,
}
