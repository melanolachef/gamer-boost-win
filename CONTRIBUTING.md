# Contributing

Thank you for helping. For anything larger than a small fix, please open an issue first so the approach can be
agreed on. Setup instructions are in the [README](README.md#development-setup).

## Branches and commits

- Branch from `main` as `feat/…`, `fix/…`, `docs/…`, `refactor/…` or `chore/…`.
- Use [Conventional Commits](https://www.conventionalcommits.org/), for example
  `feat(platform): read GPU memory usage`.

## Before opening a pull request

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/desktop; npm run build
```

- Keep each pull request focused on one change.
- Commit the regenerated files in `apps/desktop/src/generated` if Rust types changed.
- Update the documentation and `CHANGELOG.md` when behavior changes.

## Code expectations

- `unsafe` code belongs in `gbw-platform` only, with a `SAFETY` comment on every block.
- Decision logic belongs in `gbw-domain`, with unit tests.
- Never show a placeholder or estimated value as a measurement. Use `Reading::Unavailable`.
- Do not add code that injects into games, hooks them, bypasses anti-cheat or weakens Windows security.

## Proposing an optimization

Include all of the following, or the proposal cannot be accepted:

1. Technical justification, with sources
2. Conditions in which it applies
3. Safety checks
4. How it is reverted, including after a crash
5. Benchmark method and results, including inconclusive or negative ones

Contributions are licensed under the [GPL-3.0](LICENSE), like the rest of the project.
