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

#[derive(Debug, Serialize, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureDefinition {
    pub id: Uuid,
    pub feature_id: Uuid,
    pub version: i32,
    pub data_type: FeatureType,
    pub definition: Value,
    pub definition_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum FeatureType {
    Int64,
    Float64,
    String,
    Boolean,
    Timestamp,
}

impl FeatureType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Int64 => "Int64",
            Self::Float64 => "Float64",
            Self::String => "String",
            Self::Boolean => "Boolean",
            Self::Timestamp => "Timestamp",
        }
    }
}

impl std::str::FromStr for FeatureType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Int64" => Ok(Self::Int64),
            "Float64" => Ok(Self::Float64),
            "String" => Ok(Self::String),
            "Boolean" => Ok(Self::Boolean),
            "Timestamp" => Ok(Self::Timestamp),
            _ => Err(format!("Unknown feature type: {value}")),
        }
    }
}
