# Changelog

All notable changes to `jsonlatch` will be documented in this file.

## [0.1.0] - 2026-12-10

### Added
- Strict RFC 8259 JSON parser (`parse_strict`, `parse_strict_bytes`) rejecting duplicate object keys and nesting depth > 64.
- Zero-DOM SWAR `JsonTape` (`parse_strict_tape`, `parse_strict_tape_bytes`) with `#![forbid(unsafe_code)]` and Kani $2^{64}$ SWAR mask proof.
- RFC 8785 (JCS) canonicalization (`canonicalize`, `utf16_cmp`, `format_es6_number`) and SHA-256 digest (`digest_json`, `sha256_hex`).
