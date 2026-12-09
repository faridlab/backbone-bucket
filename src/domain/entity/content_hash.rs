use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::StorageBackend;

use super::*;

use thiserror::Error;

/// Domain error for deduperror operations
#[derive(Debug, Clone, Error)]
pub enum DedupError {
    #[error("{0}")]
    Message(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Conflict: {0}")]
    Conflict(String),
}

impl From<String> for DedupError {
    fn from(msg: String) -> Self {
        Self::Message(msg)
    }
}

impl From<&str> for DedupError {
    fn from(msg: &str) -> Self {
        Self::Message(msg.to_string())
    }
}

/// Strongly-typed ID for `ContentHash`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ContentHashId(pub Uuid);

impl ContentHashId {
    #[must_use]
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    #[must_use]
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for ContentHashId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for ContentHashId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for ContentHashId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ContentHashId> for Uuid {
    fn from(id: ContentHashId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for ContentHashId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for ContentHashId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentHash {
    pub id: Uuid,
    pub hash: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub storage_backend: StorageBackend,
    pub reference_count: i32,
    pub first_uploaded_at: DateTime<Utc>,
    pub last_referenced_at: DateTime<Utc>,
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl ContentHash {
    /// Create a builder for `ContentHash`
    #[must_use]
    pub fn builder() -> ContentHashBuilder {
        <ContentHashBuilder as Default>::default()
    }

    /// Create a new `ContentHash` with required fields
    #[must_use]
    pub fn new(
        hash: String,
        size_bytes: i64,
        storage_key: String,
        storage_backend: StorageBackend,
        reference_count: i32,
        first_uploaded_at: DateTime<Utc>,
        last_referenced_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            hash,
            size_bytes,
            storage_key,
            storage_backend,
            reference_count,
            first_uploaded_at,
            last_referenced_at,
            fingerprint: None,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    #[must_use]
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    #[must_use]
    pub fn typed_id(&self) -> ContentHashId {
        ContentHashId(self.id)
    }

    /// Get when this entity was created
    #[must_use]
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    #[must_use]
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    #[must_use]
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    #[must_use]
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    #[must_use]
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    #[must_use]
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `fingerprint` field (chainable)
    #[must_use]
    pub fn with_fingerprint(mut self, value: String) -> Self {
        self.fingerprint = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "hash" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.hash = v;
                    }
                }
                "size_bytes" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.size_bytes = v;
                    }
                }
                "storage_key" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.storage_key = v;
                    }
                }
                "storage_backend" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.storage_backend = v;
                    }
                }
                "reference_count" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.reference_count = v;
                    }
                }
                "first_uploaded_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.first_uploaded_at = v;
                    }
                }
                "last_referenced_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.last_referenced_at = v;
                    }
                }
                "fingerprint" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.fingerprint = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for ContentHash {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "ContentHash"
    }
}

impl backbone_core::PersistentEntity for ContentHash {
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(key) = uuid::Uuid::parse_str(&id) {
            self.id = key;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for ContentHash {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("storage_backend".to_string(), "storage_backend".to_string());
        m.insert("first_uploaded_at".to_string(), "timestamptz".to_string());
        m.insert("last_referenced_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["hash", "storage_key"]
    }
}

/// Builder for the `ContentHash` entity
///
/// Provides a fluent API for constructing `ContentHash` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct ContentHashBuilder {
    hash: Option<String>,
    size_bytes: Option<i64>,
    storage_key: Option<String>,
    storage_backend: Option<StorageBackend>,
    reference_count: Option<i32>,
    first_uploaded_at: Option<DateTime<Utc>>,
    last_referenced_at: Option<DateTime<Utc>>,
    fingerprint: Option<String>,
}

impl ContentHashBuilder {
    /// Set the `hash` field (required)
    #[must_use]
    pub fn hash(mut self, value: String) -> Self {
        self.hash = Some(value);
        self
    }

    /// Set the `size_bytes` field (required)
    #[must_use]
    pub fn size_bytes(mut self, value: i64) -> Self {
        self.size_bytes = Some(value);
        self
    }

    /// Set the `storage_key` field (required)
    #[must_use]
    pub fn storage_key(mut self, value: String) -> Self {
        self.storage_key = Some(value);
        self
    }

    /// Set the `storage_backend` field (default: `StorageBackend::default()`)
    #[must_use]
    pub fn storage_backend(mut self, value: StorageBackend) -> Self {
        self.storage_backend = Some(value);
        self
    }

    /// Set the `reference_count` field (default: `1`)
    #[must_use]
    pub fn reference_count(mut self, value: i32) -> Self {
        self.reference_count = Some(value);
        self
    }

    /// Set the `first_uploaded_at` field (default: the time `build_at` is given)
    #[must_use]
    pub fn first_uploaded_at(mut self, value: DateTime<Utc>) -> Self {
        self.first_uploaded_at = Some(value);
        self
    }

    /// Set the `last_referenced_at` field (default: the time `build_at` is given)
    #[must_use]
    pub fn last_referenced_at(mut self, value: DateTime<Utc>) -> Self {
        self.last_referenced_at = Some(value);
        self
    }

    /// Set the `fingerprint` field (optional)
    #[must_use]
    pub fn fingerprint(mut self, value: String) -> Self {
        self.fingerprint = Some(value);
        self
    }

    /// Build the `ContentHash` entity
    ///
    /// `now` fills the time defaults no setter gave.
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build_at(self, now: DateTime<Utc>) -> Result<ContentHash, String> {
        let hash = self.hash.ok_or_else(|| "hash is required".to_string())?;
        let size_bytes = self
            .size_bytes
            .ok_or_else(|| "size_bytes is required".to_string())?;
        let storage_key = self
            .storage_key
            .ok_or_else(|| "storage_key is required".to_string())?;

        Ok(ContentHash {
            id: Uuid::new_v4(),
            hash,
            size_bytes,
            storage_key,
            storage_backend: self.storage_backend.unwrap_or_default(),
            reference_count: self.reference_count.unwrap_or(1),
            first_uploaded_at: self.first_uploaded_at.unwrap_or(now),
            last_referenced_at: self.last_referenced_at.unwrap_or(now),
            fingerprint: self.fingerprint,
            metadata: AuditMetadata::default(),
        })
    }
}

// This file's extension (hand-written; ADR-0031).
#[path = "content_hash.ext.rs"]
mod content_hash_ext;
