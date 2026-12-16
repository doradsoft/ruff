# Write a checker for ruffp

A checker is a command-line executable. It can ship independently of ruffp. Start with
[no_assert.rs](examples/no_assert.rs), which walks Ruff's Python AST and reports each
`assert` statement, including those inside functions.

## Build a Rust checker

Create a binary crate with `cargo new my-checker`. Add this dependency to its Cargo.toml
and copy the example into `src/main.rs`. Pin a fork revision in your lockfile for repeatable builds.

```toml
[dependencies]
ruffp_plugin = { git = "https://github.com/doradsoft/ruff.git", branch = "main" }
```

Build with `cargo build --release` in that crate. Run
`ruffp check --plugin ./target/release/my-checker src/` (append `.exe` on Windows).
For local development you can use a path dependency pointing at this directory.

`run` calls your function once with a `Check`. Inspect `file.source` directly or call
`file.parse()` for Ruff's error-tolerant parser. Use `Finding::new(code, message, node)`
to highlight an AST node. Choose a unique prefix for your rules.

## Protocol

The host starts each explicitly named executable once per Python file. It sends a single
UTF-8 JSON object on stdin and closes the stream. For example, checking stdin sends

```json
{"method":"check/v1","path":"-","source_type":"Python","source":"assert True\n"}
```

The checker writes one JSON array to stdout and exits successfully, even when it finds
violations. Return `[]` for a clean file. Send logs to stderr.

```json
[{"code":"DEMO001","message":"Use an explicit check","start":0,"end":11}]
```

- `path` is a display name. Use the supplied source, which includes stdin and any edits
    Ruff applied during `--fix`. Source types are `Python`, `Stub`, and `Ipynb`. For notebooks
    the source contains the Python cells combined by Ruff.
- Ranges use zero-based UTF-8 byte offsets with an exclusive end. Codes use uppercase
    ASCII letters followed by digits and must be distinct from built-in codes.
- Ruff sorts and renders the findings alongside its own. A checker crash, invalid
    response or invalid range fails the command with exit code 2.
- Checkers run with your permissions and can read your environment. Only pass trusted
    executables. Files may be checked concurrently. There is no built-in process timeout.
- The first version supports diagnostics in the check command. Built-in rule selection,
    suppressions, fixes and editor integration apply only to Ruff rules. Plugin runs bypass
    the lint cache. The method name leaves room for other operations in future versions.
