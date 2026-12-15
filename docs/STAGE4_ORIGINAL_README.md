# PoE2 Field Manual — Stage 4A–4F development candidate

This is the first native service-source tranche, not an installer. The separate harness is for verification; `docs/PoE2_Field_Manual_Stage_2F_Design_Baseline.html` is the unchanged approved browser design reference. No simulated live profiles. The app-data identifier is `local.fieldmanual.stage4dev`, separate from the Stage 1 proof. On supported native developer machines install the Tauri 2 prerequisites, Rust stable, and Node. From this directory:

```
npm install
npm test
npm run build
cd src-tauri
cargo test
cd ..
npm run tauri dev
```

The dependency lockfiles must be generated and reviewed on a successful native build; versions are candidate ranges, not verified pins. Do not deploy this application for real tracking until native acceptance. The included Python fixture check is optional developer-only validation (`python tests/reference_fixture_check.py`); no shipped Python. Node's SQLite test API is experimental and is not shipped. See `docs/STAGE4_REPORT.md` and `docs/STAGE4_NATIVE_TESTS.md` for exact boundaries and results. The 3H package and policy are regression fixtures only, not installed in the harness. The guide PoB fixture must not be applied as an actual character.
