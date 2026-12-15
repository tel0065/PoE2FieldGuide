# Stage 1B native acceptance register
All items below are **NOT TESTED** unless performed on a native target. No real client log is required for the synthetic fixture tests.

| ID | Test | Expected |
|---|---|---|
| N01 | Native build and launch | Native proof label, no console panic |
| N02 | Auto Detect on Steam default/custom library | Candidate shown when log includes supported event; otherwise clear fallback |
| N03 | Browse fixture, cancel, invalid file | Cancel preserves selection; invalid file rejected |
| N04 | Start from now; append level 22 | Only new event appears; confirmed level unchanged until Apply |
| N05 | Append incomplete line, then finish | No event until newline; one event afterward |
| N06 | Other-character level and area | No application to selected character; area remains unattributed |
| N07 | Truncate or replace fixture; remove and restore | Reset reported and prior observations cleared for detected reset; unavailable status and retry |
| N08 | Stop monitoring then append | No observed updates |
| N09 | Save profile, quit, relaunch, reload | Same name and confirmed level; invalid values rejected |
| N10 | Quick Play, resize, pin on/off | No horizontal overflow; native always-on-top toggles |
| N11 | Launch second process | Existing window focused; one active app |
| N12 | Quit during monitor | No worker remains after exit; database reopen succeeds |
| N13 | Native keyboard and high-DPI | All controls reachable, visible focus, no clipping |
| N14 | Measure resource use | Report actual values and compare against ADR budgets |

## Benchmark protocol
Record OS/build, CPU, RAM, WebView version, build mode and fixture size. Use a release executable and ordinary display scaling. Record 5 cold launches, median and maximum time to usable UI; capture process tree working set/RSS including attributable WebView subprocesses (report method/shared-memory caveats); measure mean total-machine CPU for 5 minutes idle and 5 minutes with periodic fixture events; measure 10 complete-line writes to visible observation (include timer/measurement precision); measure raw executable size separately from installer and WebView prerequisites. No results are available yet. Targets in ADR-001 are not guarantees. Do not treat browser measurements as native benchmarks.
