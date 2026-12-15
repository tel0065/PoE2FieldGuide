# Stage 4R.8C.2 — Portable full-history backup contract

Status: implementation contract; not an implemented or accepted backup feature.
Base: run #6, 9219e56c07457d2672229195d5f7ceb06126fee0 (macOS M01–M06 accepted; Windows runtime testing deferred).

## Scope

A full-history backup is a portable archive of one character, not an entire application database image. Keep the verified pre-migration database backup separately. Existing format-1 current-snapshot exports and independent imports remain supported. Portable format version and SQLite schema version are independent.

Proposed format 2: one envelope, ordered complete revision records (revision number, state excluding inline planner, planner content key or null, original source/evidence/timestamp), shared planner payloads keyed by full serialized-content SHA-256, current revision identity, and parsed observation records with their event IDs and pending/applied/dismissed dispositions. Include origin profile identity as provenance, not a destination key. Preserve observation order. All required referenced planner payloads are included exactly once. No references to files on the originating computer. No raw Client.txt, credentials, private chat, monitor configuration, cursor or local path. Whole-application backup and monitor session recovery are separate stages.

## Acceptance invariants

- Export obtains a consistent read snapshot; do not mix revisions and observations from different commits.
- Validate exact format, fields, size/resource bounds, existing character and planner limits, checksums, required references, revision ordering/contiguity, latest-state consistency, timestamps, evidence and dispositions. Reject duplicates, malformed and unsupported content. A checksum detects accidental corruption, not authenticity.
- New independent profile ID generated locally. Keep original revision numbers, metadata, and event IDs; preserve applied/dismissed deduplication state. Do not activate monitoring or automatically apply pending observations. No existing profile is overwritten.
- Insert the entire verified import in a single transaction. Roll back on error, including shared planner insertions; reject invalid, missing or conflicting planner payloads. Do not persist known preview-only guide fixture data.
- Preserve existing schema 2 unless a later reviewed requirement needs a migration. Existing no-op save and restoration-as-new-revision behavior must remain intact.
- Use bounded local file export/import for history; don't require copying potentially large archives via the clipboard. Avoid writing over existing backup files without explicit approval; cancelled or interrupted file writes must not masquerade as verified backups. Limit and measure parsing/export memory and disk requirements; never silently truncate history. Exact resource limits to be selected and tested during implementation.
- Display scope and counts before importing; explicitly confirm creation of a new independent copy. Do not start a new monitor as a side effect.

## Regression gate

Round-trip a character with multiple revisions, identical and distinct planners, manual notes, restoration and all observation dispositions. Verify byte-equivalent reconstructed state, chronological metadata, isolation, retained deduplication after historical replay, existing format-1 compatibility, rejection of malformed and unsupported formats, invalid planner keys, missing planner references, conflicting IDs and revision sequence errors, cancellation, interrupted transaction rollback and app restart. Measure a large synthetic history. Test native macOS and separately Windows when available. Revision browser and granular preview are Stage 4R.8C.3; durable log lifecycle 4R.8D; storage cleanup and compaction 4R.8E.
