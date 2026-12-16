# Release Checklist

- [ ] `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass in `tools/validate` (when the validator changed).
- [ ] `cargo test --manifest-path tools/validate/Cargo.toml` passes.
- [ ] `cargo run --manifest-path tools/validate/Cargo.toml -- .` passes.
- [ ] `VERSION` and the top `CHANGELOG.md` entry agree.
- [ ] All six READMEs (`README.md` and `i18n/README.*.md`) carry the same sections, prompts, and links.
- [ ] `SKILL.md` has no TODO placeholders; detail lives in `references/`.
- [ ] Every reference is routed from the `SKILL.md` table.
- [ ] Drive letters other than `C:` appear only as role placeholders.
- [ ] Examples are labeled as designed dry runs, not real replays.
- [ ] After the release PR is merged: tag the merge commit `v<VERSION>` and publish a GitHub Release with the CHANGELOG entry (owner approval needed).
