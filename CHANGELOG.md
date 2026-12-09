# Changelog

All notable changes to `backbone-bucket` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.16.0] - 2026-12-10

### Changed

- **Breaking:** the generated code is regenerated with metaphor-schema 0.45.1. An entity's `new`
  takes the current time (`now`) instead of reading the clock, builders build with `build_at(now)`,
  and the database row mapping of each entity moved out of `domain` into
  `infrastructure/persistence/entity_io`.
- Generated handlers answer 503 when the database is unavailable instead of 500, and a generic write
  refuses a row it cannot serialise with `row_unreadable`.
- Requires backbone-core, backbone-orm and backbone-outbox 3.21.0.

### Removed

- `domain` no longer re-exports `domain::services`, which declares nothing now. Imports that nothing
  used are removed.

## [0.15.0] - 2026-12-09

### Changed

- HMAC signing returns a typed error instead of panicking. An upload form field that fails to read,
  including one drained while skipping an unused multipart field, now fails the upload. A failed
  `mark_failed`, a second runtime binding and a public URL that cannot be formed are logged instead of
  discarded.
- The crate forbids unsafe code.

### Removed

- **Breaking:** files left by the retired backbone-schema generator: the CQRS command and query
  files, projections, event subscriptions, the CLI, the integration stub and the per-entity HTTP auth
  and permission helpers. Some of these were compiled and public, so a caller that named one of those
  paths must move to the re-exported permission types and the bearer-token and `AuthContext` helpers
  the crate keeps.

## [0.14.0] - 2026-10-22

### Changed

- All five of the module's workflows now run on the engine (ADR-0035): `config.executor: engine`
  generates each workflow's spec, its `<Name>Actions` trait and the engine tables
  (`bb_workflow_instances`, `bb_workflow_steps`), and the module's builder exposes
  `background_tasks()` for the composing service to wire as the relay's sink and the
  `workflow_timer_sweep` job. What the schema cannot say is implemented in
  `src/application/workflows/<name>_workflow.ext.rs` (23 methods over the bound object storage
  and the generated services; `media_processing` needs none). Declarations were aligned to what
  the module really has: the emitted `FileUploadedEvent` and `ThreatDetectedEvent` are declared,
  `QuotaExceededEvent` carries its declared fields, the job events come from the state's own
  write hooks (no duplicate emit steps), the file-quota accounting stays with the compiled
  trigger (no double booking), UserQuota has no `reserved_bytes` to write, and share recipients
  resolve from what this module can know (bucket holds no User entity). A scheduled retry ends
  `completed` — the scheduling succeeded; the job row carries the pending state.
- State moves go through the machines' verbs: `status` writes as plain updates are refused by the
  row guard, so the upload and processing flows run `complete_upload`, `mark_safe`, `quarantine`,
  `start`, `complete`, `fail` and `retry` through the generated services as transitions.
- The `cannot_modify_completed` / `cannot_modify_deleted` / `cannot_modify_expired` rules read the
  OLD row (`$old.status`), and the CHECK constraints they had generated — which forbade reaching
  the terminal state at all on a fresh database — are dropped by migration
  `20260919050027_fix_terminal_state_checks`: no guarded write could ever complete a job, delete
  a bucket or expire a lock before.

### Added

- `BucketModule::background_tasks()` and `WorkflowServices`, with `bind_workflow_runtime`
  handing the Actions impls the storage backend and the generated services.
- `FileUploadedEvent` and `ThreatDetectedEvent` declared on StoredFile (staged by the workflows).

## [Unreleased]

### Changed

- The module's hook triggers now run (ADR-0034): `legacy_triggers` is dropped, the schema's
  `triggers:` and state `on_enter` lists compile into the models' generated write hooks, and
  what the rule language cannot say is a required method of a generated `<Model>Triggers`
  trait, implemented in `src/application/triggers/<model>_triggers.ext.rs` (76 methods; the
  slug, share-token and quota-accounting behaviours are ported from the module's own hand
  code, the rest were declarations nothing performed and are documented no-ops). Every event
  a trigger emits is declared under `events:` and staged on the write's transaction; the
  scheduled entries joined the module's job list. Two SQL-spelled trigger conditions were
  rewritten in the rule language, and the UserQuota trigger keys now name the model's real
  fields (`used_bytes`). A generic create now also enforces the declared `set:` of
  `before_create` (a quota is born with `file_count` 0 even when the caller sends otherwise).
  Requires backbone-core and backbone-orm 3.19.0 with backbone-outbox's `write-tx`.

### Added

- **`provision`** (feature `s3`): the object-storage bootstrap a service runs once per deploy as
  `<service> storage-init`, replacing the shell script around the MinIO client (`mc`), whose
  images can no longer be pulled. It creates the private and public buckets, gives the public one
  anonymous read and the private one none, and creates a least-privilege service user with a
  policy limited to those two buckets, through the RustFS admin API (`/rustfs/admin/v3`, plain
  JSON signed with SigV4). Every step is idempotent, and a changed secret rotates the user's key.
  It waits for `/health/ready` and retries while the server reports 503. `run_from_env()` reads
  the `MINIO_*` contract (`MINIO_ENDPOINT`, `MINIO_ROOT_USER`, `MINIO_ROOT_PASSWORD`,
  `MINIO_PRIVATE_BUCKET`, `MINIO_PUBLIC_BUCKET`, and optionally `MINIO_ACCESS_KEY` /
  `MINIO_SECRET_KEY` with `MINIO_SERVICE_POLICY`). `tests/provision_live.rs` proves it against a
  running RustFS when `PROVISION_TEST_ENDPOINT` is set.

## [0.4.6] - 2026-10-12

### Fixed

- A generated state-machine transition is granted by wildcard permissions (`*:*`, `<model>:*`) as
  well as the verb's own, as the rest of the permission model is.

## [0.4.5] - 2026-10-12

### Fixed

- The generated state-machine transitions check their caller's permission whatever the crate's
  features: a call with no authenticated caller is refused (401) instead of passing unchecked when
  the crate is built without `auth`.

## [0.4.4] - 2026-10-11

### Added

- State fields move only through their verbs: a generic write that moves one is reported in shadow
  (state_field_verbs_only), and a migration adds a trigger warning when a state moves along a
  transition its machine does not declare. Each machine declares who owns its verbs (verbs:
  generated | hand). Requires backbone-core 3.7.

## [0.4.3] - 2026-10-11

### Added

- 2 role checks (inactive shares and quarantined files are for admins) check writes in shadow. A
  role check asks the roles source the composing service installs; a delete guard counts the rows
  still referencing the row on the request's own connection. Requires backbone-core 3.6.

## [0.4.2] - 2026-10-11

### Added

- 5 more declared rules check every create and update in shadow (two owner checks, a monotonic
  progress rule and two expiry rules): rules that read the record before the write, the writer or
  the time of the write. A rule about time checks an update only when the update changes a field
  it reads. Requires backbone-core 3.5.

## [0.4.1] - 2026-10-11

### Added

- The schema's row rules (31: lengths, patterns, ranges and allowed values over one record's own
  fields) now check every create and update through a generated `<Entity>RowRules` write guard.
  They run in shadow: a break is logged under `backbone::write_guard` with the rule's code and the
  write goes ahead. Requires backbone-core 3.4.

## [0.1.18] - 2026-07-03

### Documentation

- Corrected the stale schema/migration commands in `CLAUDE.md` and the
  docs to the working CLI forms: `metaphor schema schema validate`
  (schema check) and `metaphor migration generate <name>` (new
  migration).

## [0.1.17] - 2026-06-20

### Added

- OpenAPI spec now documents the bulk **update** and **patch**
  endpoints alongside the existing bulk create/upsert operations, so the
  generated spec matches the twelve wired CRUD routes.

### Changed

- Dropped the OpenAPI spec from the index model's generated outputs; the
  spec is maintained under `docs/openapi/` rather than regenerated per
  index model.

## [0.1.16] - 2026-06-20

### Changed — Dedicated `bucket` database schema

- Bucket entities are now isolated under a dedicated `bucket` PostgreSQL
  schema rather than sharing `public`. Table, index and trigger
  definitions in the create migrations are schema-qualified
  (`bucket.stored_files`, …).
- Audit triggers are schema-qualified with the `bucket` schema.
- Repository table constants and seeders reference the
  `bucket`-schema-qualified table names, and seed SQL templates were
  updated to match.

### Migration

Consumers that already ran earlier migrations against `public` must
migrate existing bucket tables into the new `bucket` schema (or start
from a fresh database). New deployments pick up the `bucket` schema
automatically.

## [0.1.15] - 2026-06-20

### Added

- Integration coverage for the bulk delete, bulk restore and
  restore-all CRUD endpoints.

### Changed

- Entities always serialize optional fields and expose relation metadata
  for expansion (sparse-fieldset / relation-expansion alignment).
- DTOs accept `snake_case` input aliases across all entities (stored
  file DTOs and the remaining entity DTOs), so both `camelCase` and
  `snake_case` request bodies are accepted.
- `access_log`, `file_version` and `thumbnail` are no longer auto-wired
  as top-level CRUD resources; they are managed through their owning
  aggregates.

### Fixed

- Migrations now create the required enum types so a fresh database
  migrates cleanly.

## [0.1.14] - 2026-06-16

### Changed

- Bumped `backbone-framework` deps to v2.6.1 (relation-expansion
  alignment retag).

## [0.1.13] - 2026-06-07

### Changed

- Bumped `backbone-framework` to v2.6.0 for relation-expansion
  alignment.

## [0.1.12] - 2026-06-06

### Changed

- Bumped `backbone-framework` to v2.5.0 for field-level security
  alignment.

## [0.1.11] - 2026-06-06

### Changed

- Bumped `backbone-framework` to v2.4.0 to stay aligned with consumers
  using sparse fieldsets.

## [0.1.10] - 2026-06-05

### Changed

- Bumped `backbone-framework` to v2.3.0.

## [0.1.9] - 2026-06-04

### Changed

- Bumped `backbone-framework` to v2.2.1.

## [0.1.8] - 2026-06-02

### Changed

- Bumped `backbone-framework` to v2.2.0.

## [0.1.7] - 2026-05-17

### Added

- `AuthContextExt` trait and a bearer-token extractor for generated auth
  helpers.

### Changed

- Regenerated all four DDD layers (domain, application, infrastructure,
  presentation), seeders, routes, workflows and integration-test
  scaffolding against the patched codegen plugin. Generated entities and
  DTOs now carry feature-gated `utoipa` imports.
- Migrations renamed to the timestamp-prefixed `sqlx` convention.
- Added the `utoipa` dependency for generated OpenAPI schemas.

### Fixed

- Repaired `// <<< CUSTOM` block boundaries disturbed by regeneration
  (`with_database`, `lib.rs`, `pub mod auth`), so custom logic survives
  future regens.
- Removed orphan gRPC / GraphQL presentation modules left by earlier
  scaffolding.

## [0.1.6] - 2026-05-14

Adds the file-serving surface so consumer workspaces (e.g.
`bersihir-service`) can serve pretty-URL file downloads with auth
enforcement and real SigV4-signed S3/MinIO URLs. See
[`docs/serving.md`](docs/serving.md) for the reference. This release
also adds the multipart HTTP upload surface and a set of
consumer-ergonomics improvements (env-driven config, in-memory test
double, merged router) drawn from a pre-commit audit.

### Added — Multipart HTTP upload

- `BucketModule::upload_router::<A>(UploadConfig)` mounts five routes:
  `POST /uploads` (single-shot `multipart/form-data`),
  `POST /uploads/sessions` (initiate resumable),
  `POST /uploads/sessions/:id/parts/:n` (chunk),
  `POST /uploads/sessions/:id/complete`,
  `DELETE /uploads/sessions/:id` (abort).
- `UploadConfig`, `UploadContext`, `DEFAULT_UPLOAD_BODY_LIMIT` (256 MiB),
  `DEFAULT_CHUNK_BODY_LIMIT` (16 MiB) re-exported at crate root.
- `MultipartUploadService::check_capacity` and `record_completed_usage`
  wire the previously-unused `quota_repo` into the upload lifecycle.
- OpenAPI 3.0 operations under `/uploads/*` added to
  `docs/openapi/bucket-v2.yaml`.
- Hardened against bucket policy violations: every upload entry-point
  rejects when the bucket is `Readonly` / `Archived` (409), the body
  exceeds `max_file_size` (413), or the MIME type is not in
  `allowed_mime_types` (415).
- `#[tracing::instrument]` spans on every upload handler with body
  bytes skipped — uploads are visible in production logs without
  leaking content.
- New `BucketError` variants `InvalidInput` (400), `Conflict` (409),
  `PayloadTooLarge` (413), `UnsupportedMediaType` (415). The existing
  `IntoResponse` mapping routes each variant to the correct status.

### Added — Consumer ergonomics

- `BucketConfig::from_env()` reads the `BUCKET_STORAGE_BACKEND`,
  `BUCKET_STORAGE_ROOT`, `BUCKET_S3_*`, `BUCKET_SERVING_MODE`, … env
  vars. `BucketConfig::default()` produces a `LocalStorage` dev shape.
  Removes the biggest first-time wiring pain point.
- `BucketModule::router::<A>(RouterOptions)` returns CRUD + upload +
  serving merged into one Axum router with sensible defaults
  (`/cdn` as the serving prefix). Granular `crud_router()` /
  `upload_router()` / `serving_router()` remain for advanced
  composition.
- `InMemoryStorage` — full `ObjectStorage` impl backed by a `DashMap`,
  gated behind the new `test-utils` Cargo feature. Lets consumers test
  the upload / serving routers without touching the filesystem or S3.
- `serving_router` now requires the same `AuthExtractor + HasOwnerId`
  bound as `upload_router`. Consumers implement *one* identity-shape
  trait, not two.
- Crate-root re-exports grouped by tier (Essential / Storage / Auth /
  File ops / HTTP surfaces) with section-header comments — first-time
  readers can find the public API without grepping.
- `examples/serving/main.rs` now demonstrates both the merged
  `bucket.router()` flow and the granular three-call composition.

### Added — File-serving surface (carried over from earlier work)

- `ObjectStorage` trait (`storage::ObjectStorage`) — backend abstraction
  for `put` / `get` / `delete` / `head` / `presigned_get` /
  `presigned_put` / `public_url`.
- `LocalStorage` — filesystem backend with module-signed HMAC URLs.
  Suitable for development and single-node deployments.
- `S3Storage` — AWS S3 / MinIO backend via `aws-sdk-s3` with real
  SigV4 signing. Gated behind the default `s3` feature.
- `BucketConfig`, `StorageConfig`, `S3Config`, `ServingConfig`,
  `ServingMode` in `config::` — runtime config surface loaded through
  the existing Backbone config overlay chain.
- Pluggable authentication (`auth::AuthExtractor`) and authorization
  (`auth::AuthzPolicy`, `auth::AuthzDecision`, `DefaultOwnerOnlyPolicy`)
  traits. The module does not own identity or domain authz; consumers
  plug in their own extractor and policy.
- Mode-B serving handler (`presentation::http::serving`), exposed via
  `BucketModule::serving_router::<MyAuth>(policy)`. Responds in
  `Redirect`, `Stream`, or `SignedUrl` mode per `ServingConfig`.
- `FileService::upload` (auto-UUID key) and
  `FileService::upload_with_key` (caller-controlled key for
  human-readable paths like `public/product/image/slug.jpg`).
- `BucketError` — unified error enum with `From` into
  `backbone_core::ServiceError`.
- `BucketModule::crud_router()` alias, and new builder methods
  `.with_config(...)` and `.with_storage(...)`.
- `examples/serving/` — consumer-wiring demo that type-checks in CI.

### Changed

- `BucketModule` now carries optional `storage`, `bucket_config`, and
  `file_service` fields, plus a direct `stored_file_repository` handle
  needed by the serving handler's `find_by_storage_key` lookup.
- `Cargo.toml`: added `bytes`, `url`, and (feature-gated `s3`)
  `aws-config`, `aws-sdk-s3`, `aws-credential-types`. `s3` is in
  `default` features — MinIO-compatible SigV4 is the target deployment.
- Deprecated `CdnService` (HMAC-signed URLs not compatible with
  S3/MinIO clients). Will be removed in a later release.

### Security

- `BucketError::into_response` no longer leaks backend details in 500
  bodies. Internal-class errors (`S3`, `Io`, `Url`, `Config`, `Other`)
  now return a generic `"internal error"` body; the full error is
  captured via `tracing::error!` for operators.
- `validate_key` / `LocalStorage::resolve` check path segments for `..`
  instead of raw substring match, preventing legitimate filenames like
  `report..v2.pdf` from being rejected while still blocking traversal.

### Fixed

- S3 `get` / `head` now detect missing objects via the typed
  `GetObjectError::NoSuchKey` / `HeadObjectError::NotFound` variants
  instead of string-matching error messages.
- `S3Storage::head` safely handles negative `content_length` values via
  `u64::try_from` rather than a lossy `as u64` cast.
- Renamed the inline `humantime_serde` module to `duration_secs`; the
  previous name shadowed the published `humantime_serde` crate despite
  not accepting `"5m"` / `"1h"` strings.
- `FileService::upload_with_key` doc comment now matches behavior —
  public-prefixed keys log a debug event (not a hard rejection) when no
  public bucket is configured.

### Migration

Existing `/api/v1/bucket/*` CRUD endpoints are unchanged.

A single new migration ships in this release:

- `018_add_stored_files_storage_key_index.up.sql` — adds
  `UNIQUE INDEX idx_stored_files_storage_key ON stored_files
  (storage_key)`. Required by the mode-B serving handler, which looks
  files up by `storage_key` on every request. Without this index the
  lookup is a sequential scan and duplicate `storage_key` rows become
  possible.

- Replace any call-site of `cdn_service.get_or_generate_url(id, ...)`
  with `storage.presigned_get(&file.storage_key, ttl)?`.
- Wire `BucketModule::builder()` with `.with_config(...)` and
  `.with_storage(Arc::new(S3Storage::new(...)))` so that the new
  serving router is available.
- See `examples/serving/main.rs` for a copy-paste starting point.
