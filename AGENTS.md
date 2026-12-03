# Hard rules: ekostd

- Follow all hard rules in `/Users/revenge/code/AGENTS.md` (zero `U+2014` em dashes, never run `cargo test` or Python, scoped searches only).
- **Parallel workers / subagents must NEVER run `rustc`, `cargo`, or `cargo vip`, and must NEVER create git worktrees or `/tmp` files.** Edit only your assigned file scope directly on `master`; only the single coordinator builds `ekod` once per batch and runs uncontended verification/benchmarks.
