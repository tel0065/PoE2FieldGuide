# Accelerated native desktop integration (approved)

Decision: December 15, 2026. Two remaining planned development-harness acceptance rounds, not a waiver of defect retests or final Windows runtime testing.

1. Backup/recovery: C.2B native full-history files + C.3 revision browser and restoration preview. One combined manual batch after automated gates.
2. Monitoring/maintenance: D durable cursor, session identity and shutdown recovery + E safe storage maintenance. One combined manual batch. Never automatically delete meaningful history or modify game logs.
3. Parallel desktop integration (4G): begin on accepted run #6 schema-2 base while history work proceeds separately. Integrate F reconciliation and G validated build facts in the actual desktop shell, not additional standalone smoke-screen batches. Stage 5 follows integrated acceptance.

## Frozen UI source

Recovered original PoE2_Field_Manual_Stage_2F_Source.zip from the user's archive. SHA-256: 0489620eeba483483a89ca0d51a6cfd55c5575b228ccb474e5682b338003b9cf. ZIP integrity passed; bundled standalone HTML is byte-identical to recovered standalone design baseline (SHA-256 fe56b5da2f12b8b61849741479686e9704e90857b736a0c16aef37a9bb9d13b0). The archive's DESIGN_BASELINE.md and NATIVE_WINDOW_CONTRACT.md govern presentation and behavior. Do not redesign it. Original 674 browser checks are historical design proof, not current native results.

## Integration sequence

- First replace the sample library/profile adapters with native read-only library and monitoring service projections. Preserve IDs and revisions, null unknowns, separate recorded vs planner level, real monitor owner, no fallback to sample data on errors. The new src/desktop/native-library.ts is the first seam; no UI mounted yet.
- Port exact modular Stage 2F source and theme tokens; isolate preview-only data.js, section_data.js and integration_model.js and all demo actions from the native path. No fake builds or simulated monitoring in production.
- Wire profile management and saved planner summary; use accepted explicit dialogs and real service commands. Keep current service harness available for the two acceptance gates.
- Use real native history and monitoring adapters as those branches pass. Preserve native application ID and schema compatibility; branch integration must be reviewed and tested rather than overwrite parallel changes.
- Admit only validated canonical build facts; unresolved build links and eligibility remain unknown/unavailable. Reuse approved Header Markers, B+E layout and Settings, Quick Play window contract and theme system.
- Test integrated native Windows and macOS workflows, accessibility, resource use, actual sanitized log evidence, installation discovery and independent window semantics. Final release remains gated.

Accepted source: 9219e56c07457d2672229195d5f7ceb06126fee0 (run #6, 38 resolved macOS manual checks across builds). No production release or change to accepted baseline. Windows manual acceptance deferred. New adapter tests require execution before acceptance.
