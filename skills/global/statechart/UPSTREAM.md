# Upstream

- Source: https://github.com/cursor/plugins/tree/main/pstack/skills/statechart at commit `ae5650f` (2026-11-02), MIT (`LICENSE`, copied from `pstack/LICENSE`).
- Changes: none to the files kept. Left out `scripts/test/` (376 files, 3.6 MB of corpus fixtures); fetch them from upstream to run the skill's own tests.
- Update: download the upstream folder into a scratch dir, review `scripts/run.ts` for new downloads, rsync over this folder with `--exclude scripts/test/`, bump the commit above.
- Local check 2026-11-02: the upstream `Counter` corpus spec ran on this Mac with bun; TLC 1.7.4 (checksum-pinned) and Temurin 25 are installed through mise under ~/.local/share/mise/installs/. If mise cannot download behind the corporate proxy, set `TLA2TOOLS=<path to tla2tools.jar>` and `JAVA=<java binary>`.
- Sheets: `disable-model-invocation: true` stays, so the Skill tool will not auto-load it; hand a sheet the path `skills/statechart/SKILL.md` to read.
