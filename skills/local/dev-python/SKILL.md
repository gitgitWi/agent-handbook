---
name: dev-python
description: Activate locally when implementing or reviewing a Python service, library, script, or API in the current repository. Covers virtualenv isolation, pinned dependencies, repository layering, pytest, import checks, and image gates.
---

# dev-python

## 1. Architecture & Folder Conventions

- Use `.venv` for local isolation. Do not install project dependencies into the global Python environment.
- Keep dependencies pinned through the repository contract: `pyproject.toml`, `requirements.txt`, or the lockfile already in use.
- Respect the repository's layer split. Do not let API handlers accumulate domain or persistence logic if the project separates those layers.
- Deployment workflow changes are their own blast-radius slice.
- Never extend notebooks as production automation. Move reusable logic into importable modules.
- Never create, modify, print, or copy credential JSON files.

## 2. Implementation & Code Style

- Activate or invoke tools through `.venv` explicitly. Verification evidence must show the isolated environment, not whatever Python happened to be first in `PATH`.
- Test placement: follow the Python API boundary in [guides/testing.md](../../../guides/testing.md). Use an in-process client or direct handler invocation for narrow integration tests, SQLite for simple storage contracts, and Testcontainers where real database behavior matters.
- Keep pure parsing, validation, and decision logic in functions that can be unit-tested without network or framework state.
- Do not catch broad exceptions to keep a worker alive unless the boundary and logging behavior are explicit.

## 3. Delivery & Verification

Minimum gates:

```text
venv install   pinned install or sync command → exit 0
tests          .venv/bin/pytest or repository pytest command → exit 0
import check   python -c 'import <package>' using the venv → exit 0
format         pinned formatter check → exit 0
image          docker build or repository image task → exit 0 when deploy config changed
```

Never publish packages, push images, or run deployment workflows from an agent verification gate.

## Human Reference

For people, not for agents to recite.

- [Google Python Style Guide](https://google.github.io/styleguide/pyguide.html)
