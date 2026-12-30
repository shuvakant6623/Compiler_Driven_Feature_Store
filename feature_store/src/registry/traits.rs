use crate::domain::models::{DataSource, Entity, Feature, FeatureGroup, Project, FeatureDefinition};
use crate::error::FeatureStoreError;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait ProjectRepository {
    async fn create(
        &self, 
        project: &Project
    ) -> Result<(), FeatureStoreError>;
    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<Project>, FeatureStoreError>;
    async fn list(
        &self, 
        project_id: Uuid
    ) -> Result<Vec<Project>, FeatureStoreError>;
    async fn delete(
        &self, 
        id: Uuid, 
        project_id: Uuid
    ) -> Result<bool, FeatureStoreError>;
}

#[async_trait]
pub trait EntityRepository {
    async fn create(
        &self, 
        entity: &Entity
    ) -> Result<(), FeatureStoreError>;
    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<Entity>, FeatureStoreError>;
    async fn list(
        &self, 
        project_id: Uuid
    ) -> Result<Vec<Entity>, FeatureStoreError>;
    async fn delete(
        &self, 
        id: Uuid, 
        project_id: Uuid
    ) -> Result<bool, FeatureStoreError>;
}

#[async_trait]
pub trait DataSourceRepository {
    async fn create(
        &self, 
        data_source: &DataSource
    ) -> Result<(), FeatureStoreError>;
    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<DataSource>, FeatureStoreError>;
    async fn list_by_project(
        &self, 
        project_id: Uuid
    ) -> Result<Vec<DataSource>, FeatureStoreError>;
    async fn delete(
        &self, 
        id: Uuid, 
        project_id: Uuid
    ) -> Result<bool, FeatureStoreError>;
}

#[async_trait]
pub trait FeatureGroupRepository {
    async fn create(
        &self, 
        feature_group: &FeatureGroup
    ) -> Result<(), FeatureStoreError>;
    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<FeatureGroup>, FeatureStoreError>;
    async fn list(
        &self, 
        project_id: Uuid
    ) -> Result<Vec<FeatureGroup>, FeatureStoreError>;
    async fn delete(
        &self, 
        id: Uuid, 
        project_id: Uuid
    ) -> Result<bool, FeatureStoreError>;
}

#[async_trait]
pub trait FeatureRepository {
    async fn create(
        &self, 
        feature: &Feature
    ) -> Result<(), FeatureStoreError>;
    async fn get_by_id(
        &self,
        id: Uuid,
        project_id: Uuid,
    ) -> Result<Option<Feature>, FeatureStoreError>;
    async fn list(
        &self, 
        project_id: Uuid
    ) -> Result<Vec<Feature>, FeatureStoreError>;
    async fn delete(
        &self, 
        id: Uuid, 
        project_id: Uuid
    ) -> Result<bool, FeatureStoreError>;
}

#[async_trait]
pub trait FeatureDefinitionRepository {
    async fn create (
        &self,
        feature_definition: &FeatureDefinition
    ) -> Result<(), FeatureStoreError>;

    async fn get_by_id (
        &self,
        id: Uuid,
        feature_id: Uuid,
    ) -> Result<Option<FeatureDefinition>, FeatureStoreError>;

    async fn list_by_feature (
        &self,
        feature_id: Uuid,
    ) -> Result<Vec<FeatureDefinition>, FeatureStoreError>;

    async fn delete (
        &self, 
        id: Uuid,
        feature_id: Uuid,
    ) -> Result<bool, FeatureStoreError>;

}