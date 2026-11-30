# Hard rules: ekostd

- Follow all hard rules in `/Users/revenge/code/AGENTS.md` (zero `U+2014` em dashes, never run `cargo test` or Python, scoped searches only).
- **Parallel workers / subagents must NEVER run `rustc`, `cargo`, or `cargo vip`.** Workers only analyze code and return clean unified diffs (`/tmp/*.patch`); only the single coordinator builds `ekod` once per batch (`cargo vip build --language-roots`) and runs uncontended verification/benchmarks.
