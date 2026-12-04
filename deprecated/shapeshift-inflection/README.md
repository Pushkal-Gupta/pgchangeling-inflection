# shapeshift-inflection (moved)

This crate moved to
[`pgchangeling-inflection`](https://crates.io/crates/pgchangeling-inflection), a Rust port of
the Python package inflection 0.5.1. The repository is now
[Pushkal-Gupta/pgchangeling-inflection](https://github.com/Pushkal-Gupta/pgchangeling-inflection).

Version 0.1.1 is the last release of `shapeshift-inflection`. It only re-exports
`pgchangeling-inflection` 0.2, so existing code keeps building, and it will not be updated
again. To move:

```sh
cargo remove shapeshift-inflection
cargo add pgchangeling-inflection
```

then change `use shapeshift_inflection::...` to `use pgchangeling_inflection::...`. The
functions and their signatures are the same as in 0.1.0. One answer changed in 0.2.0, to
match Python: `parameterize` with a separator that names a group Python refuses as an
identifier, such as `\g<a²>`, now gives `PatternError` instead of `IndexError`.

MIT licence, as before; the notice is in [LICENSE](LICENSE).
