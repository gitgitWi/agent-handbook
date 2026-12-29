# Upstream

- Source: https://github.com/cursor/plugins/tree/main/pstack/skills/statechart at commit `eb55343` (`eb55343ae3a4756eb49fee9367d1e870992414b4`, 2026-11-30), MIT (`LICENSE`, copied from `pstack/LICENSE`).
- Changes:
  - Left out `scripts/test/` (corpus fixtures); fetch them from upstream to run the skill's own tests.
  - Local patch in `scripts/frontends/view.ts` (`json()`): reject projected key collisions (e.g. `1` and `"1"` both mapping to `"1"`) with an error instead of silently overwriting entries via `Object.fromEntries` (resolves PR #1 review finding).
  - Upstream `0b46ec3` moved `killGroup` into `scripts/kill.ts` using native `process.kill(-pid, "SIGKILL")` on POSIX and `taskkill /pid <pid> /t /f` on Windows (called by `scripts/janitor.ts`), resolving the PR #1 `/bin/sh` `kill -s KILL` portability finding.
- Download audit (`eb55343`, 2026-12-29): `scripts/run.ts` keeps checksum-pinned `tla2tools.jar@1.7.4` (`sha256:936a2620...`) and `java@temurin-25` via `mise`; new `scripts/lean/toolchain.ts` pins `leanprover/lean4` `v4.34.1` release zips with per-platform `sha256` checksums via `mise`.
- Update: download the upstream folder into a scratch dir, review `scripts/run.ts` and `scripts/lean/toolchain.ts` for new downloads, rsync over this folder with `--exclude scripts/test/ --exclude UPSTREAM.md --exclude LICENSE`, reapply or drop the `scripts/frontends/view.ts` patch if upstream fixes it, bump the commit above.
- Local check 2026-11-02 (at `ae5650f`): the upstream `Counter` corpus spec ran on this Mac with bun; TLC 1.7.4 (checksum-pinned) and Temurin 25 are installed through mise under ~/.local/share/mise/installs/. If mise cannot download behind a proxy, set `TLA2TOOLS=<path to tla2tools.jar>` and `JAVA=<java binary>`. Lean 4 (`v4.34.1`) mode was added in upstream `4d5593e` and has not yet been executed locally.
- Sheets: `disable-model-invocation: true` stays, so the Skill tool will not auto-load it; hand a sheet the path `skills/global/statechart/SKILL.md` to read.
