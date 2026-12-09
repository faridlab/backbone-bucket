use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::CommentStatus;

use super::*;

use crate::domain::state_machine::{FileCommentState, FileCommentStateMachine, StateMachineError};

use thiserror::Error;

/// Domain error for commenterror operations
#[derive(Debug, Clone, Error)]
pub enum CommentError {
    #[error("{0}")]
    Message(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Conflict: {0}")]
    Conflict(String),
}

impl From<String> for CommentError {
    fn from(msg: String) -> Self {
        Self::Message(msg)
    }
}

impl From<&str> for CommentError {
    fn from(msg: &str) -> Self {
        Self::Message(msg.to_string())
    }
}

/// Strongly-typed ID for `FileComment`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FileCommentId(pub Uuid);

impl FileCommentId {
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

impl std::fmt::Display for FileCommentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for FileCommentId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for FileCommentId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<FileCommentId> for Uuid {
    fn from(id: FileCommentId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for FileCommentId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for FileCommentId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileComment {
    pub id: Uuid,
    pub file_id: Uuid,
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub content: String,
    pub annotation_region: Option<serde_json::Value>,
    pub mentions: Vec<Uuid>,
    pub resolved: bool,
    pub resolved_by: Option<Uuid>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub(crate) status: CommentStatus,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl FileComment {
    /// Create a builder for `FileComment`
    #[must_use]
    pub fn builder() -> FileCommentBuilder {
        <FileCommentBuilder as Default>::default()
    }

    /// Create a new `FileComment` with required fields
    #[must_use]
    pub fn new(
        file_id: Uuid,
        user_id: Uuid,
        content: String,
        mentions: Vec<Uuid>,
        resolved: bool,
        status: CommentStatus,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            file_id,
            user_id,
            parent_id: None,
            content,
            annotation_region: None,
            mentions,
            resolved,
            resolved_by: None,
            resolved_at: None,
            status,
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
    pub fn typed_id(&self) -> FileCommentId {
        FileCommentId(self.id)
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
    pub fn status(&self) -> &CommentStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `parent_id` field (chainable)
    #[must_use]
    pub fn with_parent_id(mut self, value: Uuid) -> Self {
        self.parent_id = Some(value);
        self
    }

    /// Set the `annotation_region` field (chainable)
    #[must_use]
    pub fn with_annotation_region(mut self, value: serde_json::Value) -> Self {
        self.annotation_region = Some(value);
        self
    }

    /// Set the `resolved_by` field (chainable)
    #[must_use]
    pub fn with_resolved_by(mut self, value: Uuid) -> Self {
        self.resolved_by = Some(value);
        self
    }

    /// Set the `resolved_at` field (chainable)
    #[must_use]
    pub fn with_resolved_at(mut self, value: DateTime<Utc>) -> Self {
        self.resolved_at = Some(value);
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
    pub fn transition_to(&mut self, new_state: FileCommentState) -> Result<(), StateMachineError> {
        let current = self.status.to_string().parse::<FileCommentState>()?;
        let mut sm = FileCommentStateMachine::from_state(current);
        sm.transition_to_state(new_state)?;
        self.status = new_state
            .to_string()
            .parse::<CommentStatus>()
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
                "user_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.user_id = v;
                    }
                }
                "parent_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.parent_id = v;
                    }
                }
                "content" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.content = v;
                    }
                }
                "annotation_region" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.annotation_region = v;
                    }
                }
                "mentions" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.mentions = v;
                    }
                }
                "resolved" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.resolved = v;
                    }
                }
                "resolved_by" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.resolved_by = v;
                    }
                }
                "resolved_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.resolved_at = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for FileComment {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "FileComment"
    }
}

impl backbone_core::PersistentEntity for FileComment {
    fn state_fields() -> &'static [&'static str] {
        &["status"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("file_id", "bucket.stored_files", "id"),
            backbone_core::Reference::new("user_id", "users", "id"),
            backbone_core::Reference::new("parent_id", "bucket.file_comments", "id"),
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

impl backbone_orm::EntityRepoMeta for FileComment {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("file_id".to_string(), "uuid".to_string());
        m.insert("user_id".to_string(), "uuid".to_string());
        m.insert("parent_id".to_string(), "uuid".to_string());
        m.insert("status".to_string(), "comment_status".to_string());
        m.insert("resolved_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["content"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("file", "stored_files", "fileId"),
            ("parent", "file_comments", "parentId"),
        ]
    }
}

/// Builder for the `FileComment` entity
///
/// Provides a fluent API for constructing `FileComment` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct FileCommentBuilder {
    file_id: Option<Uuid>,
    user_id: Option<Uuid>,
    parent_id: Option<Uuid>,
    content: Option<String>,
    annotation_region: Option<serde_json::Value>,
    mentions: Option<Vec<Uuid>>,
    resolved: Option<bool>,
    resolved_by: Option<Uuid>,
    resolved_at: Option<DateTime<Utc>>,
    status: Option<CommentStatus>,
}

impl FileCommentBuilder {
    /// Set the `file_id` field (required)
    #[must_use]
    pub fn file_id(mut self, value: Uuid) -> Self {
        self.file_id = Some(value);
        self
    }

    /// Set the `user_id` field (required)
    #[must_use]
    pub fn user_id(mut self, value: Uuid) -> Self {
        self.user_id = Some(value);
        self
    }

    /// Set the `parent_id` field (optional)
    #[must_use]
    pub fn parent_id(mut self, value: Uuid) -> Self {
        self.parent_id = Some(value);
        self
    }

    /// Set the `content` field (required)
    #[must_use]
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }

    /// Set the `annotation_region` field (optional)
    #[must_use]
    pub fn annotation_region(mut self, value: serde_json::Value) -> Self {
        self.annotation_region = Some(value);
        self
    }

    /// Set the `mentions` field (required)
    #[must_use]
    pub fn mentions(mut self, value: Vec<Uuid>) -> Self {
        self.mentions = Some(value);
        self
    }

    /// Set the `resolved` field (default: `false`)
    #[must_use]
    pub fn resolved(mut self, value: bool) -> Self {
        self.resolved = Some(value);
        self
    }

    /// Set the `resolved_by` field (optional)
    #[must_use]
    pub fn resolved_by(mut self, value: Uuid) -> Self {
        self.resolved_by = Some(value);
        self
    }

    /// Set the `resolved_at` field (optional)
    #[must_use]
    pub fn resolved_at(mut self, value: DateTime<Utc>) -> Self {
        self.resolved_at = Some(value);
        self
    }

    /// Set the `status` field (default: `CommentStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: CommentStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Build the `FileComment` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<FileComment, String> {
        let file_id = self
            .file_id
            .ok_or_else(|| "file_id is required".to_string())?;
        let user_id = self
            .user_id
            .ok_or_else(|| "user_id is required".to_string())?;
        let content = self
            .content
            .ok_or_else(|| "content is required".to_string())?;
        let mentions = self
            .mentions
            .ok_or_else(|| "mentions is required".to_string())?;

        Ok(FileComment {
            id: Uuid::new_v4(),
            file_id,
            user_id,
            parent_id: self.parent_id,
            content,
            annotation_region: self.annotation_region,
            mentions,
            resolved: self.resolved.unwrap_or(false),
            resolved_by: self.resolved_by,
            resolved_at: self.resolved_at,
            status: self.status.unwrap_or_default(),
            metadata: AuditMetadata::default(),
        })
    }
}

// This file's extension (hand-written; ADR-0031).
#[path = "file_comment.ext.rs"]
mod file_comment_ext;
