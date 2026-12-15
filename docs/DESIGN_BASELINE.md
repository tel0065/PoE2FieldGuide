# Stage 2F — Consolidated design baseline

## Scope and acceptance

Stage 2E-R1 is accepted by the user's instruction to proceed. The only specifically requested visual adjustment is the Settings gear. Stage 2F consolidates the actual modular HTML code into one versioned review baseline, without changing the approved workflows or introducing new game mechanics. It is a browser design proof, not a production/native release. Preserve prior source and PDF archives. No new dependencies.

## Design decisions to preserve

| Area | Baseline requirement | Acceptance / evidence |
|---|---|---|
| Shell and navigation | Build Library home; character-specific and application groups; independently collapsible sidebar; dedicated gameplay sections; Equipment short label | 2A, 2B, 2C, 2D regression suites |
| Command Center | B+E hybrid adaptive three-column layout; four width presets; reorder, move, hide and restore; blank spacer with adjustable height; pinned panel position guarded; header drag handle right; accessible movement controls | Dashboard and customization suites; R1/R2 revisions |
| Panel identity | Header Markers: category icon, subtle tint and top rail; neutral consistent panel body; all colors theme-driven | Dashboard and theme tests |
| Character management | One independent record per character; selective import review, source provenance, refresh undo; preserve manually tracked rewards, currency and notes | Library suite; mock adapters only |
| Level guide | Inspect exact level without altering recorded level; one action per row; nine stages/100 levels; eligibility not ownership | Dedicated views suite |
| Skills | One skill entry per identity; recommendation first; explicit conditions and phases; unknown is not absent; inline upgrade targets; comparison collapsed by default; full priority sequence with unique supports highlighted; role independent of configuration | R3/R4 suites |
| Currency | Reference candidates with eligibility caveats; separated action button | Dedicated and revision suites |
| Passives | Step N display; original P### searchable; exact node IDs; 124 planned/122 conservative contingent; numerical budgets not legal graph validation | Dedicated and revision suites |
| Equipment/campaign | Distinct recorded vs target; manual permanent reward confirmation; shared profile state; no automatic completion on area entry | Dedicated/integration suites |
| Combat/reference | Stage-aware guide references, pack/boss views; future original art and searchable research | Dedicated suite |
| Game Integration | Dedicated workspace, noninteractive status, setup shortcut, Auto Detect/Browse, recovery/from now/configure only, preview-only observations, review identity and weak evidence, unresolved records protected | 2D/R1 suites; no actual filesystem |
| Status and notifications | Bottom status bar; purple plug, blue check, amber clock, green activity, gray pause, red unplug; 850 ms single pulse, soft two-tone enabled at 35%, toasts optional/off, important-only unread default, separate read/dismiss/resolve; upward Notification Center and history; reduced motion | R1 suite |
| Settings | Two-pane category interface, live preview, switches and volume; gear shared across header/sidebar/heading; immediate session-only preferences | R2 suite; corrected eight-tooth gear in 2F |
| Quick Play | Briefing and Focus, independently configurable sections; one click opens/focuses separate 480 × 800 browser companion, main workspace preserved; no mandatory resize; shared owner state and single audio delivery; compact fallback when popup blocked | Quick and companion suites; see native contract |

## Consolidation changes

- Replaced the previous stylized six-lobe glyph with a conventional eight-tooth radial cog, recessed root outline and circular center bore. One definition in `src/app.js`, inherits currentColor; no new palette literals. Header/sidebar/settings heading all reuse it.
- Centralized current revision label (`DESIGN_REVISION`) and updated Settings > About and browser document title. Removed stale Stage 2A reference text in unused legacy detail helper.
- Rebuilt standalone HTML from actual 2E-R1 source. Only app.js, settings.js, index.html changed in source. The integration and recommendation fixtures are unchanged; no new production claims.
- Reassembled all 13 browser regression suites. Legacy selectors updated for Appearance category, Done footer, current revision metadata and dedicated integration page. The historical clear-history assertion now verifies the exact unresolved IDs survive while reviewed events clear and applied level remains. This matches existing behavior; no app rule changed. No tests skipped.

## Open production gates (do not freeze as implemented)

- Stage 1B supported-OS native compilation, file picker, SQLite, lifecycle, actual performance and resource metrics; native independent window contract (DPI, geometry, close semantics, pin, focus, minimize/hide). Browser fallback is only proof.
- Real persistent character/profile/appearance/layout/notification state, backup/migration and single authoritative Rust service. Arbitrary column resizing and drag-autoscroll remain deferred. Session-only state is explicitly disclosed.
- Actual PoB decoding, native local file discovery, read-only Client.txt parser and monitoring, robust session/character identity, duplicate and log rotation handling. Log review queue and notifications must have appropriate durable retention. Do not store raw chat text.
- Build-neutral engine, canonical game data, actual eligibility/ownership/socket/inventory-aware actions, real earned passive budgets and graph connectivity, gear/recovery thresholds, exact reward and trial handling. Sample scenario contents must not be presented as actual character calculations.
- Theme library and full accessibility (screen readers, keyboard, contrast, motion, scaling), gameplay/manual verification, release/licenses. Preserve original artwork; no new approximations. No game injection, input automation or game modification.

## Stage 3 next: canonical data normalization

1. Recover and checksum the final `Blades_of_the_Blackguard_Complete_Package_1_4.zip` and exact planner/route data; retain final Field Manual and full guide PDFs independently. Read final correction layers, not just Stage 6 draft or preview JS. Use PDF skill if inspecting or editing PDFs.
2. Inventory and document source precedence, version/patch and known discrepancies. Verify uncertain mechanics against appropriate current game evidence and actual source data; distinguish provisional assumptions, verified facts, manual acceptance and unsupported mechanics. Do not silently substitute game changes or resolve 122 vs 124 without evidence.
3. Define versioned build-neutral schema and validation with stable IDs, cross-references, progression/eligibility conditions, provenance and uncertainty; skills, support variants, acquisition priorities, resource tiers/socket upgrades, weapon set constraints, passive graph and conditional branches, rewards, gear, Spirit, rotations and art metadata. Keep character ownership separate from guide targets.
4. Normalize Blackguard from final source, preserve approved exact 124 route rows and conditional final points, all 100 levels, 20 gem milestones, 29 archived reward records and four trials as baseline counts subject to reconciliation; detect discrepancies explicitly instead of blindly preserving counts. Preserve 8 original illustration hashes and source IDs. Build-neutral validation with a distinct second synthetic fixture, not a second playable recommendation claim.
5. Produce data package, schema, provenance/discrepancy register, machine-checkable tests, migration/compatibility rules and review checkpoint; no mass UI rewrite or native import claims in Stage 3. Stage 4 moves into persistence and real adapters only after canonical data gate.

## Review

Confirm the corrected icon and overall consolidated design, then proceed to Stage 3. Stage 2F is a design baseline ready for approval; previous stages remain accepted, except where the handoff explicitly identifies an open native or production gate.
