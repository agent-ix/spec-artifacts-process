# spec-artifacts-process

## Commands

```bash
make install        # npm ci in spec_artifacts_process/semantic: TypeSpec compiler, emitter, semantic-core
make schemas        # emit spec_artifacts_process/schemas/ from semantic/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # npm ci in tools/: the pinned Quire CLI and upstream modules
make test           # cargo test: strict Quire validation of tests/fixtures
make lint           # schemas-check, cargo fmt --check, clippy
make format         # cargo fmt
```

Types live only in `spec_artifacts_process/semantic/main.tsp`; never hand-edit
the emitted `schemas/<Model>.json`. The manifest, the frontmatter schemas,
`mappings.yaml` and the templates are hand-written. Tests are Rust
(`tests/*.rs`) over the fixtures in `tests/fixtures/`. There is no Python in
this repository.
