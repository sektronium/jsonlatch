# jsonlatch v0.1.0 — Lightweight Threat Model

| ID | Threat & Attack Surface | Control | Verification |
| --- | --- | --- | --- |
| JL-01 | Duplicate-key JSON smuggling (`{"role":"user","role":"admin"}`) where gateway and backend pick different occurrences | `parse_strict`, `parse_strict_bytes`, `parse_strict_tape`, and `parse_strict_tape_bytes` reject duplicate keys fail-closed | `duplicate_keys_rejected`, `large_object_duplicate_detection_is_linear_and_serde_enforces_depth` |
| JL-02 | Stack exhaustion / DoS via deeply nested JSON (`[[[[...]]]]`) | Hard nesting cap `MAX_JSON_DEPTH = 64` enforced iteratively in both DOM and `JsonTape` parsers | `depth_cap_64`, `conformance_rfc8259_jsontestsuite` |
| JL-03 | Signature / hash malleability across JSON serializers (key order, `-0.0`, whitespace, UTF-16 vs UTF-8 sorting, ES6 float formatting) | RFC 8785 (JCS) `canonicalize`, `utf16_cmp`, `format_es6_number`, and `digest_json` (SHA-256) | `conformance_rfc8785_jcs` (Appendix B vectors), `canonical_key_sort_is_utf16_not_byte_order`, `es6_number_vectors` |
| JL-04 | Bitwise SWAR borrow-propagation bug skipping `"` / `\` / control bytes `< 0x20` | `swar_json_str_special_mask` proved equivalent to scalar byte-by-byte oracle over all $2^{64}$ words | Kani proof `prove_swar_json_str_special_mask_equivalence` (`0/9` failed) |
