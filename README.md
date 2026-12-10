# jsonlatch

[![CI](https://github.com/sektronium/jsonlatch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sektronium/jsonlatch/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/jsonlatch.svg)](https://crates.io/crates/jsonlatch)
[![docs.rs](https://docs.rs/jsonlatch/badge.svg)](https://docs.rs/jsonlatch)
[![Release v0.1.0](https://img.shields.io/github/v/release/sektronium/jsonlatch?label=release)](https://github.com/sektronium/jsonlatch/releases/tag/v0.1.0)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![MSRV: Rust 1.88](https://img.shields.io/badge/MSRV-Rust%201.88-orange.svg)](Cargo.toml)
[![Unsafe: Forbidden](https://img.shields.io/badge/unsafe-forbid-brightgreen.svg)](Cargo.toml)

**Strict RFC 8259 JSON parser (duplicate-key & depth > 64 rejection), zero-DOM SWAR `JsonTape`, and RFC 8785 (JCS) canonicalization for Rust — `#![forbid(unsafe_code)]`, zero async runtime, and Kani-verified SWAR scanning.**

Extracted from [`selektron`](https://github.com/sektronium/selektron) as a standalone infrastructure primitive for cryptographic signing, webhook/gateway validation, policy engines, and deterministic hashing.

> **Maturity & honest scope (`v0.1.0` — Initial Release, `2026-12-10`).**
> `jsonlatch` enforces strict RFC 8259 syntax, rejects duplicate object keys and nesting depth > `64` fail-closed, and produces deterministic RFC 8785 JCS output + SHA-256 digests. Kani/CBMC symbolic verification covers the $2^{64}$ SWAR string-scanner mask; full parser conformance is validated via RFC 8259 JSONTestSuite and RFC 8785 Appendix B suites. See [`docs/LIMITS.md`](docs/LIMITS.md) and [`docs/SCOREBOARD.md`](docs/SCOREBOARD.md).

---

## Verification scoreboard (`2026-12-10`)

| Layer | Evidence & Command | Measured Result |
| --- | --- | --- |
| **Symbolic model checking (SWAR)** | `cargo kani` (`prove_swar_json_str_special_mask_equivalence` over all $2^{64}$ 8-byte words) | **1/1 VERIFIED** (`0` of `9` CBMC checks failed; `0.095s`) |
| **RFC conformance & unit tests** | `cargo test` (`unit` + `conformance_rfc8259_jsontestsuite` + `conformance_rfc8785_jcs` + doctests) | **14/14 passed** (`0` failures) |
| **Memory / UB** | `cargo +nightly miri test --lib` | **8/8 passed** (`1` large-object stress test skipped under Miri; zero UB) |
| **Compiler & lint discipline** | `cargo clippy --all-targets -- -D warnings` & `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | `#![forbid(unsafe_code)]`, `unwrap`/`expect`/`panic` denied in production, `0` warnings |
| **Supply-chain audit** | `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

---

## Quickstart

```toml
[dependencies]
jsonlatch = "0.1.0"
```

```rust
use jsonlatch::{canonicalize, digest_json, parse_strict, parse_strict_tape};

// 1. Strict RFC 8259 parsing rejects duplicate object keys fail-closed
assert!(parse_strict(r#"{"a":1,"a":2}"#).is_err());

// 2. RFC 8785 (JCS) canonicalization + SHA-256 digest
let val = parse_strict(r#"{"b": 1, "a": [true, -0.0]}"#).unwrap();
assert_eq!(canonicalize(&val).unwrap(), r#"{"a":[true,0],"b":1}"#);
assert_eq!(digest_json(&val).unwrap().len(), 64);

// 3. Zero-DOM SWAR tape parsing (no intermediate heap DOM tree)
let tape = parse_strict_tape(r#"{"tool":"read_file","limit":10}"#).unwrap();
assert!(!tape.nodes().is_empty());
```

---

## Documentation map

| Document | Contents |
| --- | --- |
| [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) | Threat mapping (duplicate-key smuggling, stack exhaustion, JCS signature malleability, SWAR borrow bugs) |
| [`docs/SCOREBOARD.md`](docs/SCOREBOARD.md) | Kani/CBMC SWAR proof, RFC 8259 / RFC 8785 conformance, Miri, and verification commands |
| [`docs/LIMITS.md`](docs/LIMITS.md) | Explicit technical limits, non-goals, and trade-offs |
| [`ROADMAP.md`](ROADMAP.md) | Path from `v0.1.0` to `v1.0.0` SemVer freeze |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history |
| [`SECURITY.md`](SECURITY.md) | Vulnerability disclosure policy |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Contributor workflow and local verification gates |
| [`NOTICE`](NOTICE) | Attribution notice |


---

<!-- ECOSYSTEM:START -->
## Ecosystem

| Component | Role | Crate / Artifact |
| --- | --- | --- |
| [`netlatch`](https://github.com/sektronium/netlatch) | SSRF defense, DNS pinning & `#![no_std]` IP/CIDR classification | [`netlatch`](https://crates.io/crates/netlatch) · [`netlatch-ip`](https://crates.io/crates/netlatch-ip) (`v0.1.0`) |
| [`jsonlatch`](https://github.com/sektronium/jsonlatch) | Strict RFC 8259 parser, zero-DOM SWAR `JsonTape` & RFC 8785 JCS | [`jsonlatch`](https://crates.io/crates/jsonlatch) (`v0.1.0`) |
| [`latticelatch`](https://github.com/sektronium/latticelatch) | Fail-closed monotonic policy lattice (`Allow < RequireApproval < Deny`) | [`latticelatch`](https://crates.io/crates/latticelatch) (`v0.1.0`) |
| [`selektron`](https://github.com/sektronium/selektron) | Policy engine, MCP governance & verification orchestrator | [GitHub Releases](https://github.com/sektronium/selektron/releases) (`v0.1.0`) |
<!-- ECOSYSTEM:END -->
---

## License & attribution

Dual-licensed under either of:

- **MIT License** ([`LICENSE-MIT`](LICENSE-MIT))
- **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE))

at your option. Copyright (c) 2026 João Víctor Oliveira Santos (`sektronium`). See [`NOTICE`](NOTICE).
