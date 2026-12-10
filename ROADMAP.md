# jsonlatch Roadmap (`v0.1.0` -> `v1.0.0`)

## `v0.1.0` (Current — `2026-12-10`)
- Strict RFC 8259 DOM (`parse_strict`) and zero-DOM SWAR `JsonTape` (`parse_strict_tape`).
- RFC 8785 (JCS) `canonicalize`, `utf16_cmp`, `format_es6_number`, and `digest_json`.
- Kani $2^{64}$ SWAR proof, RFC 8259 / RFC 8785 conformance suites, and Miri verification.

## `v0.2.x` (Pre-1.0 Hardening)
- Make `serde_json` and `sha2` optional features so core strict parsing + JCS has zero crypto/serde dependencies by default.
- Add `cargo-fuzz` differential targets (`DOM == Tape`, JCS idempotency).

## `v1.0.0` (SemVer Freeze)
- Lock public types and error variants under `cargo-semver-checks`.
