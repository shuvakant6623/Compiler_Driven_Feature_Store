CREATE TABLE projects (
    id UUID PRIMARY KEY,

    name TEXT NOT NULL,
    description TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_projects_name
        CHECK (LENGTH(TRIM(name)) > 0)
);

CREATE TABLE entities (
    id UUID PRIMARY KEY,

    project_id UUID NOT NULL,

    name TEXT NOT NULL,
    join_key TEXT[] NOT NULL,
    description TEXT,

    CONSTRAINT fk_entities_project
        FOREIGN KEY (project_id)
        REFERENCES projects(id)
        ON DELETE RESTRICT,

    CONSTRAINT uq_entities_project_name
        UNIQUE (project_id, name),

    CONSTRAINT uq_entities_project_id
        UNIQUE (project_id, id),

    CONSTRAINT chk_entities_join_key
        CHECK (
            CARDINALITY(join_key) > 0
            AND ARRAY_POSITION(join_key, NULL) IS NULL
        ),

    CONSTRAINT chk_entities_name
        CHECK (name ~ '^[a-z][a-z0-9_]*$')
);

CREATE TABLE data_sources (
    id UUID PRIMARY KEY,

    project_id UUID NOT NULL,

    name TEXT NOT NULL,
    source_type TEXT NOT NULL,

    timestamp_column TEXT,
    location TEXT NOT NULL,

    description TEXT,

    CONSTRAINT fk_data_sources_project
        FOREIGN KEY (project_id)
        REFERENCES projects(id)
        ON DELETE RESTRICT,

    CONSTRAINT uq_data_sources_project_name
        UNIQUE (project_id, name),

    CONSTRAINT uq_data_sources_project_id
        UNIQUE (project_id, id),

    CONSTRAINT chk_data_sources_name
        CHECK (LENGTH(TRIM(name)) > 0),

    CONSTRAINT chk_data_sources_source_type
        CHECK (LENGTH(TRIM(source_type)) > 0),

    CONSTRAINT chk_data_sources_location
        CHECK (LENGTH(TRIM(location)) > 0),

    CONSTRAINT chk_data_sources_timestamp_column
        CHECK (
            timestamp_column IS NULL
            OR LENGTH(TRIM(timestamp_column)) > 0
        )
);

CREATE TABLE features (
    id UUID PRIMARY KEY,

    project_id UUID NOT NULL,
    entity_id UUID NOT NULL,

    name TEXT NOT NULL,
    description TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_features_project
        FOREIGN KEY (project_id)
        REFERENCES projects(id)
        ON DELETE RESTRICT,

    CONSTRAINT fk_features_entity
        FOREIGN KEY (project_id, entity_id)
        REFERENCES entities(project_id, id)
        ON DELETE RESTRICT,

    CONSTRAINT uq_features_project_entity_name
        UNIQUE (project_id, entity_id, name),

    CONSTRAINT uq_features_project_entity_id
        UNIQUE (project_id, entity_id, id),

    CONSTRAINT chk_features_name
        CHECK (name ~ '^[a-z][a-z0-9_]*$')
);

CREATE TABLE feature_definitions (
    id UUID PRIMARY KEY,

    feature_id UUID NOT NULL,

    version INTEGER NOT NULL,

    data_type TEXT NOT NULL,

    definition JSONB NOT NULL,

    definition_hash TEXT NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_feature_definitions_feature
        FOREIGN KEY (feature_id)
        REFERENCES features(id)
        ON DELETE RESTRICT,

    CONSTRAINT uq_feature_definitions_version
        UNIQUE (feature_id, version),

    CONSTRAINT uq_feature_definitions_hash
        UNIQUE (feature_id, definition_hash),

    CONSTRAINT chk_feature_definitions_version
        CHECK (version > 0),

    CONSTRAINT chk_feature_definitions_data_type
        CHECK (
            data_type IN (
                'Int64',
                'Float64',
                'String',
                'Boolean',
                'Timestamp'
            )
        ),

    CONSTRAINT chk_feature_definitions_json
        CHECK (JSONB_TYPEOF(definition) = 'object'),

    CONSTRAINT chk_feature_definitions_hash
        CHECK (definition_hash ~ '^[a-f0-9]{64}$')
);

CREATE TABLE feature_groups (
    id UUID PRIMARY KEY,

    project_id UUID NOT NULL,
    entity_id UUID NOT NULL,

    name TEXT NOT NULL,
    description TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_feature_groups_project
        FOREIGN KEY (project_id)
        REFERENCES projects(id)
        ON DELETE RESTRICT,

    CONSTRAINT fk_feature_groups_entity
        FOREIGN KEY (project_id, entity_id)
        REFERENCES entities(project_id, id)
        ON DELETE RESTRICT,

    CONSTRAINT uq_feature_groups_project_entity_name
        UNIQUE (project_id, entity_id, name),

    CONSTRAINT uq_feature_groups_project_entity_id
        UNIQUE (project_id, entity_id, id),

    CONSTRAINT chk_feature_groups_name
        CHECK (name ~ '^[a-z][a-z0-9_]*$')
);

CREATE TABLE feature_group_features (
    project_id UUID NOT NULL,
    entity_id UUID NOT NULL,

    feature_group_id UUID NOT NULL,
    feature_id UUID NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT pk_feature_group_features
        PRIMARY KEY (feature_group_id, feature_id),

    CONSTRAINT fk_feature_group_features_group
        FOREIGN KEY (
            project_id,
            entity_id,
            feature_group_id
        )
        REFERENCES feature_groups(
            project_id,
            entity_id,
            id
        )
        ON DELETE CASCADE,

    CONSTRAINT fk_feature_group_features_feature
        FOREIGN KEY (
            project_id,
            entity_id,
            feature_id
        )
        REFERENCES features(
            project_id,
            entity_id,
            id
        )
        ON DELETE CASCADE
);
