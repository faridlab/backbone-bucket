use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::ConversionStatus;

use super::*;

use crate::domain::state_machine::{
    ConversionJobState, ConversionJobStateMachine, StateMachineError,
};

use thiserror::Error;

/// Domain error for conversionerror operations
#[derive(Debug, Clone, Error)]
pub enum ConversionError {
    #[error("{0}")]
    Message(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Conflict: {0}")]
    Conflict(String),
}

impl From<String> for ConversionError {
    fn from(msg: String) -> Self {
        Self::Message(msg)
    }
}

impl From<&str> for ConversionError {
    fn from(msg: &str) -> Self {
        Self::Message(msg.to_string())
    }
}

/// Strongly-typed ID for `ConversionJob`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConversionJobId(pub Uuid);

impl ConversionJobId {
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

impl std::fmt::Display for ConversionJobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for ConversionJobId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for ConversionJobId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ConversionJobId> for Uuid {
    fn from(id: ConversionJobId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for ConversionJobId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for ConversionJobId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionJob {
    pub id: Uuid,
    pub source_file_id: Uuid,
    pub target_format: String,
    pub(crate) status: ConversionStatus,
    pub conversion_options: Option<serde_json::Value>,
    pub result_file_id: Option<Uuid>,
    pub progress: i32,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl ConversionJob {
    /// Create a builder for `ConversionJob`
    #[must_use]
    pub fn builder() -> ConversionJobBuilder {
        <ConversionJobBuilder as Default>::default()
    }

    /// Create a new `ConversionJob` with required fields
    #[must_use]
    pub fn new(
        source_file_id: Uuid,
        target_format: String,
        status: ConversionStatus,
        progress: i32,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            source_file_id,
            target_format,
            status,
            conversion_options: None,
            result_file_id: None,
            progress,
            error_message: None,
            started_at: None,
            completed_at: None,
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
    pub fn typed_id(&self) -> ConversionJobId {
        ConversionJobId(self.id)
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
    pub fn status(&self) -> &ConversionStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `conversion_options` field (chainable)
    #[must_use]
    pub fn with_conversion_options(mut self, value: serde_json::Value) -> Self {
        self.conversion_options = Some(value);
        self
    }

    /// Set the `result_file_id` field (chainable)
    #[must_use]
    pub fn with_result_file_id(mut self, value: Uuid) -> Self {
        self.result_file_id = Some(value);
        self
    }

    /// Set the `error_message` field (chainable)
    #[must_use]
    pub fn with_error_message(mut self, value: String) -> Self {
        self.error_message = Some(value);
        self
    }

    /// Set the `started_at` field (chainable)
    #[must_use]
    pub fn with_started_at(mut self, value: DateTime<Utc>) -> Self {
        self.started_at = Some(value);
        self
    }

    /// Set the `completed_at` field (chainable)
    #[must_use]
    pub fn with_completed_at(mut self, value: DateTime<Utc>) -> Self {
        self.completed_at = Some(value);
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
    pub fn transition_to(
        &mut self,
        new_state: ConversionJobState,
    ) -> Result<(), StateMachineError> {
        let current = self.status.to_string().parse::<ConversionJobState>()?;
        let mut sm = ConversionJobStateMachine::from_state(current);
        sm.transition_to_state(new_state)?;
        self.status = new_state
            .to_string()
            .parse::<ConversionStatus>()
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
                "source_file_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.source_file_id = v;
                    }
                }
                "target_format" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.target_format = v;
                    }
                }
                "conversion_options" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.conversion_options = v;
                    }
                }
                "result_file_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.result_file_id = v;
                    }
                }
                "progress" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.progress = v;
                    }
                }
                "error_message" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.error_message = v;
                    }
                }
                "started_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.started_at = v;
                    }
                }
                "completed_at" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.completed_at = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for ConversionJob {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "ConversionJob"
    }
}

impl backbone_core::PersistentEntity for ConversionJob {
    fn state_fields() -> &'static [&'static str] {
        &["status"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("source_file_id", "bucket.stored_files", "id"),
            backbone_core::Reference::new("result_file_id", "bucket.stored_files", "id"),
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

impl backbone_orm::EntityRepoMeta for ConversionJob {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("source_file_id".to_string(), "uuid".to_string());
        m.insert("result_file_id".to_string(), "uuid".to_string());
        m.insert("status".to_string(), "conversion_status".to_string());
        m.insert("started_at".to_string(), "timestamptz".to_string());
        m.insert("completed_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["target_format"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("sourceFile", "stored_files", "sourceFileId"),
            ("resultFile", "stored_files", "resultFileId"),
        ]
    }
}

/// Builder for the `ConversionJob` entity
///
/// Provides a fluent API for constructing `ConversionJob` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct ConversionJobBuilder {
    source_file_id: Option<Uuid>,
    target_format: Option<String>,
    status: Option<ConversionStatus>,
    conversion_options: Option<serde_json::Value>,
    result_file_id: Option<Uuid>,
    progress: Option<i32>,
    error_message: Option<String>,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
}

impl ConversionJobBuilder {
    /// Set the `source_file_id` field (required)
    #[must_use]
    pub fn source_file_id(mut self, value: Uuid) -> Self {
        self.source_file_id = Some(value);
        self
    }

    /// Set the `target_format` field (required)
    #[must_use]
    pub fn target_format(mut self, value: String) -> Self {
        self.target_format = Some(value);
        self
    }

    /// Set the `status` field (default: `ConversionStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: ConversionStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Set the `conversion_options` field (optional)
    #[must_use]
    pub fn conversion_options(mut self, value: serde_json::Value) -> Self {
        self.conversion_options = Some(value);
        self
    }

    /// Set the `result_file_id` field (optional)
    #[must_use]
    pub fn result_file_id(mut self, value: Uuid) -> Self {
        self.result_file_id = Some(value);
        self
    }

    /// Set the `progress` field (default: `0`)
    #[must_use]
    pub fn progress(mut self, value: i32) -> Self {
        self.progress = Some(value);
        self
    }

    /// Set the `error_message` field (optional)
    #[must_use]
    pub fn error_message(mut self, value: String) -> Self {
        self.error_message = Some(value);
        self
    }

    /// Set the `started_at` field (optional)
    #[must_use]
    pub fn started_at(mut self, value: DateTime<Utc>) -> Self {
        self.started_at = Some(value);
        self
    }

    /// Set the `completed_at` field (optional)
    #[must_use]
    pub fn completed_at(mut self, value: DateTime<Utc>) -> Self {
        self.completed_at = Some(value);
        self
    }

    /// Build the `ConversionJob` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<ConversionJob, String> {
        let source_file_id = self
            .source_file_id
            .ok_or_else(|| "source_file_id is required".to_string())?;
        let target_format = self
            .target_format
            .ok_or_else(|| "target_format is required".to_string())?;

        Ok(ConversionJob {
            id: Uuid::new_v4(),
            source_file_id,
            target_format,
            status: self.status.unwrap_or_default(),
            conversion_options: self.conversion_options,
            result_file_id: self.result_file_id,
            progress: self.progress.unwrap_or(0),
            error_message: self.error_message,
            started_at: self.started_at,
            completed_at: self.completed_at,
            metadata: AuditMetadata::default(),
        })
    }
}

// This file's extension (hand-written; ADR-0031).
#[path = "conversion_job.ext.rs"]
mod conversion_job_ext;
