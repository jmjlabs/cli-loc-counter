# cli-loc-counter

A fast, zero-dependency multi-language Source Lines of Code (SLOC) analyzer in Rust. Recursively walks repositories (skipping `.git`, `target`, `node_modules`, and `dist`), classifies blank, single-line comment, block-comment, and code lines per language, and prints a summary table sorted by code volume.

---

## Architecture

```text
  target paths --> [ scan_path() ] (skips .git, target, node_modules, dist)
                          |
                          v
                 [ detect_language(ext) ] -> LangSpec { line_comment, block_start, block_end }
                          |
                          v
                 [ analyze_source() ] -> FileStats { files, blank, comment, code }
                          |
                          v
                 [ BTreeMap<Language, FileStats> ] -> format_report() -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Language extension registry (`LangSpec`), block-comment state machine (`analyze_source`), directory walker, and table formatter. |
| `src/main.rs` | `clap` CLI accepting one or more file/directory paths. |
| `tests/cli.rs` | Integration test scanning a temporary multi-file directory. |

---

## Design Decisions & Trade-Offs

- **Data-Driven `LangSpec` Table:** Adding support for a new language requires a single match arm defining its line and block comment delimiters, keeping the line classifier completely language-agnostic.
- **Built-In Noise Filtering:** Automatically skips `.git`, `target`, `node_modules`, `dist`, `build`, and `.venv` directories so reports reflect authored source code rather than vendored artifacts.
- **Graceful Non-UTF-8 Skip:** Uses `fs::read_to_string` safely so binary files matching an extension never crash a repository scan.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single pass over all scanned source bytes. |
| Space Complexity | `O(F + L)` | Largest file buffer `F` + small `BTreeMap` of `L` languages. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-loc-counter .
./target/release/cli-loc-counter src/ tests/

make test && make lint
```

---

## Key Engineering Learnings

- **Single-Line Block Comments (`/* ... */`):** Checking whether the remainder of the line after `block_start` already contains `block_end` prevents getting stuck in `in_block = true` for inline block comments.
- **Sorting Output by Code Volume:** Ranking languages by descending code lines surfaces the primary stack immediately.
