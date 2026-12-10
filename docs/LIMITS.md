# jsonlatch v0.1.0 — Technical Limits & Non-Goals

- **Finite IEEE-754 numbers:** RFC 8785 (JCS) forbids `NaN` and `Infinity`; `canonicalize` rejects non-finite floats fail-closed.
- **Hard depth cap:** `MAX_JSON_DEPTH = 64` is a compile-time constant in `v0.1.0`.
- **Escaped-string throughput trade-off:** plain strings and objects benefit from the `0 unsafe` SWAR scanner, while heavily escaped strings trade peak throughput for strict RFC 8259 validation without `unsafe`.
- **Kani scope:** symbolic verification covers `swar_json_str_special_mask` ($2^{64}$ words); full parser and JCS formatting are verified via RFC 8259/8785 conformance suites and Miri.
