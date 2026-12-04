# pre92 — VPROJ foundation (stage 1)

VPROJ v1 is a ZIP of editable project files plus a root `manifest.toml`.
The manifest records project identity, package version, declared minimum engine version,
entry point, file sizes and SHA-256 digests. Digests detect corruption, not authenticity.
The manifest is packaging metadata and is not extracted into the editable project.
Lua and source PAM files are preserved. No scripts are executed during import.
Python 3.11+ is required for the current standalone tool.

```powershell
py -3 tools/vproj.py pack projects/pvz_playtest PvZ2.pvz.vproj
py -3 tools/vproj.py verify PvZ2.pvz.vproj
py -3 tools/vproj.py unpack PvZ2.pvz.vproj D:/VelesProjects/pvz_playtest
py -3 tools/test_vproj.py
```
The output file and destination directory must not exist; the destination parent must exist.
The tool excludes .git, target, builds, saves, __pycache__, logs and campaign-progress-*.
Only regular files are supported. Limits: 20,000 entries, 128 MiB per file, 2 GiB total.
Minimum engine version is recorded and displayed, not enforced yet. Entry-point existence
is checked; actual game semantics are not validated by this tool. Campaign-free projects
can be packaged, but pre91.1's game compiler still requires a campaign.

Tests: 8 Python unit tests; 625-file PvZ Playtest round trip matched byte for byte.
No Rust source changes. GUI import/export, native Rust API, repository cleanup, license
selection, standalone campaign-free builds, and Windows console changes remain pending.
