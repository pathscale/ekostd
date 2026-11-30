# Compiler feature probes

The language crates here (`core`, `alloc`, `compiler_builtins`) define the hooks the rustc front
end expects: lang items, internal attributes, how an intrinsic is declared. rustc changes those
between releases. This directory is how the same source builds under more than one rustc
without naming a release anywhere.

Each `<name>.rs` is a complete `no_core` crate that uses exactly one such hook.
`cargo vip build --language-roots <the parent of this directory>` compiles every file here alone,
with the stage 0 flags, and passes `--cfg <name>` to the language crates exactly when the file
compiles. The result of each probe, with the compiler message for one that was not accepted,
is in `<target>/stage0-logs/language-features.txt`.

To support another compiler: build, read the first error in a language crate, add a probe for
the hook it names, and gate that one declaration on the new `cfg`. Gate on the feature, never
on a version number.
