use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::SharePermission;
use super::ShareStatus;
use super::ShareType;

use super::*;

use crate::domain::state_machine::{FileShareState, FileShareStateMachine, StateMachineError};

/// Strongly-typed ID for `FileShare`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FileShareId(pub Uuid);

impl FileShareId {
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

impl std::fmt::Display for FileShareId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for FileShareId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for FileShareId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<FileShareId> for Uuid {
    fn from(id: FileShareId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for FileShareId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for FileShareId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileShare {
    pub id: Uuid,
    pub file_id: Uuid,
    pub owner_id: Uuid,
    pub token: String,
    pub share_type: ShareType,
    pub permission: SharePermission,
    pub shared_with: Vec<Uuid>,
    pub password_hash: Option<String>,
    pub max_downloads: Option<i32>,
    pub download_count: i32,
    pub expires_at: Option<DateTime<Utc>>,
    pub(crate) status: ShareStatus,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_by: Option<Uuid>,
    pub message: Option<String>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl FileShare {
    /// Create a builder for `FileShare`
    #[must_use]
    pub fn builder() -> FileShareBuilder {
        <FileShareBuilder as Default>::default()
    }

    /// Create a new `FileShare` with required fields
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "one parameter per required column; use builder() for a wide entity"
    )]
    pub fn new(
        file_id: Uuid,
        owner_id: Uuid,
        token: String,
        share_type: ShareType,
        permission: SharePermission,
        shared_with: Vec<Uuid>,
        download_count: i32,
        status: ShareStatus,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            file_id,
            owner_id,
            token,
            share_type,
            permission,
            shared_with,
            password_hash: None,
            max_downloads: None,
            download_count,
            expires_at: None,
            status,
            revoked_at: None,
            revoked_by: None,
            message: None,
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
    pub fn typed_id(&self) -> FileShareId {
        FileShareId(self.id)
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

    /// Get the current status
    #[must_use]
    pub fn status(&self) -> &ShareStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `password_hash` field (chainable)
    #[must_use]
    pub fn with_password_hash(mut self, value: String) -> Self {
        self.password_hash = Some(value);
        self
    }

    /// Set the `max_downloads` field (chainable)
    #[must_use]
    pub fn with_max_downloads(mut self, value: i32) -> Self {
        self.max_downloads = Some(value);
        self
    }

    /// Set the `expires_at` field (chainable)
    #[must_use]
    pub fn with_expires_at(mut self, value: DateTime<Utc>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Set the `revoked_at` field (chainable)
    #[must_use]
    pub fn with_revoked_at(mut self, value: DateTime<Utc>) -> Self {
        self.revoked_at = Some(value);
        self
    }

    /// Set the `revoked_by` field (chainable)
    #[must_use]
    pub fn with_revoked_by(mut self, value: Uuid) -> Self {
        self.revoked_by = Some(value);
        self
    }

    /// Set the `message` field (chainable)
    #[must_use]
    pub fn with_message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }

    // ==========================================================
    // State Machine
    // ==========================================================

    /// Transition to a new state via the `status` state machine.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transition is not permitted from the current state.
    /// Use this method instead of assigning `self.status` directly.
    pub fn transition_to(&mut self, new_state: FileShareState) -> Result<(), StateMachineError> {
        let current = self.status.to_string().parse::<FileShareState>()?;
        let mut sm = FileShareStateMachine::from_state(current);
        sm.transition_to_state(new_state)?;
        self.status = new_state
            .to_string()
            .parse::<ShareStatus>()
            .map_err(StateMachineError::InvalidState)?;
        Ok(())
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "file_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.file_id = v;
                    }
                }
                "owner_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.owner_id = v;
                    }
                }
                "token" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.token = v;
                    }
                }
                "share_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.share_type = v;
                    }
                }
                "permission" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.permission = v;
                    }
                }
                "shared_with" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.shared_with = v;
                    }
                }
                "password_hash" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.password_hash = v;
                    }
                }
                "max_downloads" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.max_downloads = v;
                    }
                }
                "download_count" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.download_count = v;
                    }
                }
                "expires_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.expires_at = v;
                    }
                }
                "revoked_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.revoked_at = v;
                    }
                }
                "revoked_by" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.revoked_by = v;
                    }
                }
                "message" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.message = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for FileShare {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "FileShare"
    }
}

impl backbone_core::PersistentEntity for FileShare {
    fn write_protected_fields() -> &'static [&'static str] {
        &["password_hash"]
    }
    fn state_fields() -> &'static [&'static str] {
        &["status"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("file_id", "bucket.stored_files", "id"),
            backbone_core::Reference::new("owner_id", "users", "id"),
        ];
        REFERENCES
    }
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

impl backbone_orm::EntityRepoMeta for FileShare {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("file_id".to_string(), "uuid".to_string());
        m.insert("owner_id".to_string(), "uuid".to_string());
        m.insert("share_type".to_string(), "share_type".to_string());
        m.insert("permission".to_string(), "share_permission".to_string());
        m.insert("status".to_string(), "share_status".to_string());
        m.insert("expires_at".to_string(), "timestamptz".to_string());
        m.insert("revoked_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["token"]
    }
    fn secret_fields() -> &'static [&'static str] {
        &["passwordHash"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("file", "stored_files", "fileId")]
    }
}

/// Builder for the `FileShare` entity
///
/// Provides a fluent API for constructing `FileShare` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct FileShareBuilder {
    file_id: Option<Uuid>,
    owner_id: Option<Uuid>,
    token: Option<String>,
    share_type: Option<ShareType>,
    permission: Option<SharePermission>,
    shared_with: Option<Vec<Uuid>>,
    password_hash: Option<String>,
    max_downloads: Option<i32>,
    download_count: Option<i32>,
    expires_at: Option<DateTime<Utc>>,
    status: Option<ShareStatus>,
    revoked_at: Option<DateTime<Utc>>,
    revoked_by: Option<Uuid>,
    message: Option<String>,
}

impl FileShareBuilder {
    /// Set the `file_id` field (required)
    #[must_use]
    pub fn file_id(mut self, value: Uuid) -> Self {
        self.file_id = Some(value);
        self
    }

    /// Set the `owner_id` field (required)
    #[must_use]
    pub fn owner_id(mut self, value: Uuid) -> Self {
        self.owner_id = Some(value);
        self
    }

    /// Set the `token` field (required)
    #[must_use]
    pub fn token(mut self, value: String) -> Self {
        self.token = Some(value);
        self
    }

    /// Set the `share_type` field (default: `ShareType::default()`)
    #[must_use]
    pub fn share_type(mut self, value: ShareType) -> Self {
        self.share_type = Some(value);
        self
    }

    /// Set the `permission` field (default: `SharePermission::default()`)
    #[must_use]
    pub fn permission(mut self, value: SharePermission) -> Self {
        self.permission = Some(value);
        self
    }

    /// Set the `shared_with` field (required)
    #[must_use]
    pub fn shared_with(mut self, value: Vec<Uuid>) -> Self {
        self.shared_with = Some(value);
        self
    }

    /// Set the `password_hash` field (optional)
    #[must_use]
    pub fn password_hash(mut self, value: String) -> Self {
        self.password_hash = Some(value);
        self
    }

    /// Set the `max_downloads` field (optional)
    #[must_use]
    pub fn max_downloads(mut self, value: i32) -> Self {
        self.max_downloads = Some(value);
        self
    }

    /// Set the `download_count` field (default: `0`)
    #[must_use]
    pub fn download_count(mut self, value: i32) -> Self {
        self.download_count = Some(value);
        self
    }

    /// Set the `expires_at` field (optional)
    #[must_use]
    pub fn expires_at(mut self, value: DateTime<Utc>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Set the `status` field (default: `ShareStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: ShareStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Set the `revoked_at` field (optional)
    #[must_use]
    pub fn revoked_at(mut self, value: DateTime<Utc>) -> Self {
        self.revoked_at = Some(value);
        self
    }

    /// Set the `revoked_by` field (optional)
    #[must_use]
    pub fn revoked_by(mut self, value: Uuid) -> Self {
        self.revoked_by = Some(value);
        self
    }

    /// Set the `message` field (optional)
    #[must_use]
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }

    /// Build the `FileShare` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<FileShare, String> {
        let file_id = self
            .file_id
            .ok_or_else(|| "file_id is required".to_string())?;
        let owner_id = self
            .owner_id
            .ok_or_else(|| "owner_id is required".to_string())?;
        let token = self.token.ok_or_else(|| "token is required".to_string())?;
        let shared_with = self
            .shared_with
            .ok_or_else(|| "shared_with is required".to_string())?;

        Ok(FileShare {
            id: Uuid::new_v4(),
            file_id,
            owner_id,
            token,
            share_type: self.share_type.unwrap_or_default(),
            permission: self.permission.unwrap_or_default(),
            shared_with,
            password_hash: self.password_hash,
            max_downloads: self.max_downloads,
            download_count: self.download_count.unwrap_or(0),
            expires_at: self.expires_at,
            status: self.status.unwrap_or_default(),
            revoked_at: self.revoked_at,
            revoked_by: self.revoked_by,
            message: self.message,
            metadata: AuditMetadata::default(),
        })
    }
}

// This file's extension (hand-written; ADR-0031).
#[path = "file_share.ext.rs"]
mod file_share_ext;
