# spec-objects-safety

## Commands

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_safety/schemas/ from typespec/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # build the pinned Quire CLI and install upstream modules into tools/
make test           # cargo test: Quire over tests/fixtures and the skeletons
make lint           # schemas-check, cargo fmt --check, clippy
make format         # cargo fmt
```

Types live only in `typespec/main.tsp`; never hand-edit `schemas/`. The
manifest is hand-written. Tests are Rust (`tests/*.rs`) over the fixture
corpus in `tests/fixtures/`. There is no Python in this repository.
