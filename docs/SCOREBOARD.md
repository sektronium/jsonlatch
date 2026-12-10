# jsonlatch v0.1.0 — Verification Scoreboard

Measured on `2026-12-10` (`Intel Core i5-1145G7 @ 2.60GHz`, WSL2 Linux `6.6.87`,
Rust `1.100.0`, `Kani 0.68.0` / `CBMC 6.11.0`).

## 1. Symbolic Model Checking (`cargo kani`)

| Harness | Domain covered | CBMC assertions | Result | Time |
| --- | --- | ---: | --- | ---: |
| `json::kani_proofs::prove_swar_json_str_special_mask_equivalence` | All $2^{64}$ 8-byte `u64` words | `0` of `9` failed | **VERIFIED** | `0.095s` |

## 2. Conformance, UB & Static Gates

- **RFC 8259 / JSONTestSuite (`tests/conformance_rfc8259_jsontestsuite.rs`):** passed.
- **RFC 8785 / JCS Appendix B (`tests/conformance_rfc8785_jcs.rs`):** passed.
- **Miri (`cargo +nightly miri test --lib`):** `8/8` passed (`1` large-object stress test ignored under Miri; zero UB).
- **Supply-chain (`cargo deny check`):** `advisories ok, bans ok, licenses ok, sources ok`.
- **Linting:** `#![forbid(unsafe_code)]`, `clippy::{unwrap_used, expect_used, panic} = "deny"`, `RUSTDOCFLAGS="-D warnings"`.
