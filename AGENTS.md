# Instructions for AI PRs

1. **Minimal diff**: Solve the task with the least new code. No refactoring or extra features unless asked.
2. **Reuse existing code**: Check internal helpers and standards before adding anything new. Do not introduce new external dependencies for simple tasks.
3. **Safety & Quality**:
   - Never break callers or data validation.
   - Run `rustfmt --edition 2024` on modified files.
4. **Documentation && Comments**:
   - Do not document internal functions whose logic is obvious from their name and code.
   - For non-obvious moments or complex edge cases, add a clear, precise, and concise comment or docstring (maximum 2 lines).
5. **Testing**: Every piece of new logic or bug fix must be covered by unit or integration tests in the same PR. Follow existing testing conventions and reuse the project's test infrastructure.
6. **Summary**: Provide a clear, precise, expressive, and concise summary of what was changed in the PR description.

# Repository guide

## Layout & architecture
- Root crate `dom_query` (edition 2024, MSRV 1.85); `dom-query-bench` is a workspace member only for criterion benchmarks (`publish = false`).
- Public API in `src/lib.rs`: `Document` (`src/document.rs`), `Selection` (`src/selection.rs`), and `NodeRef`/`NodeId`/`Tree` (`src/node/`, `src/dom_tree/`).
- `Tree` stores nodes in an arena `Vec` addressed by `NodeId`; parent/child/sibling links are raw `Option<NodeId>` fields. Any mutation must preserve those invariants — integration tests for mutations assert with `doc.tree.validate()`.
- Two selector engines: default CSS matching via `selectors`/`cssparser` (`src/matcher.rs`, `src/css.rs`); optional `mini_selector` feature has its own limited parser (`src/mini_selector/`).
- Features (default: `markdown`): `markdown`, `atomic` (makes `Document` `Send`), `hashbrown`, `mini_selector`, `checked-node-mutations`. The last adds ancestor-move checks only on `NodeRef`; low-level `Tree` moves stay unchecked.

## Commands
- Full test matrix (as CI runs it): `cargo nextest run --all-targets` and `cargo nextest run --all-targets --all-features`, plus `cargo test --doc --all-features`.
- Single test: `cargo nextest run --test selection-query -E 'test(prefix_or_name)'`.
- Markdown compliance suite: `cargo nextest run --test md-roundtrip` (needs network on first run; fetches CommonMark/GFM specs into gitignored `test-md-fixtures/`). It has `test = false` in `Cargo.toml`, so plain `cargo test` will not run it.
- Lint (CI denies warnings): `cargo clippy --all-targets --all-features -- -D warnings`.
- WASM tests: `cargo test --target wasm32-unknown-unknown` (runner configured in `.cargo/config.toml`); all-features variant in CI.
- Benchmarks: `cargo bench -p dom-query-bench --bench <name>`.

## Test conventions
- Tests live in `tests/*.rs` and share fixtures/constants via `mod data;` (`tests/data.rs`, `test-pages/`).
- Integration tests use dual test attributes to support both native and wasm:
  `#[cfg_attr(not(target_arch = "wasm32"), test)]` / `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]`.
- Feature-gated test files start with `#![cfg(feature = "...")]` (e.g. `tests/tree-safe-mutations.rs`, `tests/md-roundtrip.rs`).
