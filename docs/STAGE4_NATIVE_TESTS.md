# Native acceptance checklist (all NOT TESTED)

Use synthetic characters and temporary Client.txt copies first. Do not test by overwriting a real game log. Keep the original Stage 1 N01–N14 gates open.

| ID | Test | Expected |
|---|---|---|
| 4A01 | Build/launch and create two named profiles, blank levels | Distinct IDs, unknown level, persisted on reopen |
| 4A02 | Edit and save; stale revision from second window/test | Conflict, no mutation of newer data |
| 4A03 | Export and import copy, invalid backup/version | Distinct identity, invalid rejected; current-state-only export |
| 4A04 | Restore earlier revision | New revision, prior snapshot preserved |
| 4A05 | Simulate interrupted write or locked DB | No partial mutation; visible failure |
| 4B01 | Paste exact PT.8 XML and code | Equivalent review; 40/40/20; 19/18/18 selection; apply disabled |
| 4B02 | Import actual personal PoB XML/code | Match active tree/group/items; no assumption about ownership |
| 4B03 | Invalid XML, DTD, oversized compressed input, missing IDs | Bounded rejection without write |
| 4C01 | Select only level or class, then refresh | Other fields untouched, review bound to profile/revision/digest |
| 4C02 | Change profile before applying review | Reject stale or other-profile review |
| 4D01 | Read sanitized supported current 1.0 log | Recognized levels and area; unsupported ignored; no chat persisted |
| 4D02 | Append incomplete line, finish with CRLF | Exactly one recognized observation |
| 4D03 | Recover large log | Newest 8 MiB only; partial leading line discarded |
| 4E01 | Discover Steam and standalone/custom install, Browse/cancel | Only known or manually chosen readable Client.txt; no auto start |
| 4E02 | Rotate, truncate, remove and restore | Reset or unavailable state; no crash; known identical-anchor limitation noted |
| 4E03 | Stop and quit during monitoring | No background worker persists |
| 4F01 | Replay same log, restart and dismiss | Durable dedup, no reappearance after dismiss |
| 4F02 | Other character, area, stale level, same name across leagues | No automatic apply; require explicit correct identity confirmation |
| 4F03 | Pending observations with DB lock, retry | Visible error and no silently applied updates; review bounded recovery on restart |
| 4F04 | Multi-window state and actual Stage 3 facts integration | Still requires implementation, not claimed |
