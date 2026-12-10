//! # jsonlatch
//!
//! Strict RFC 8259 JSON parser (duplicate-key and depth > 64 rejection),
//! zero-DOM SWAR [`JsonTape`], and RFC 8785 (JCS) canonicalization —
//! `#![forbid(unsafe_code)]`, zero async runtime, and Kani-verified SWAR scanning.
//!
//! ## Quickstart
//!
//! ```rust
//! use jsonlatch::{canonicalize, digest_json, parse_strict, parse_strict_tape};
//!
//! // 1. Strict RFC 8259 parsing rejects duplicate object keys fail-closed
//! assert!(parse_strict(r#"{"a":1,"a":2}"#).is_err());
//!
//! // 2. RFC 8785 JCS canonicalization + SHA-256 digest
//! let val = parse_strict(r#"{"b": 1, "a": [true, -0.0]}"#).unwrap();
//! assert_eq!(canonicalize(&val).unwrap(), r#"{"a":[true,0],"b":1}"#);
//! assert_eq!(digest_json(&val).unwrap().len(), 64);
//!
//! // 3. Zero-DOM SWAR tape parsing
//! let tape = parse_strict_tape(r#"{"tool":"read_file","limit":10}"#).unwrap();
//! assert!(!tape.nodes().is_empty());
//! ```

#![forbid(unsafe_code)]

/// Maximum JSON nesting depth enforced fail-closed by [`parse_strict`] and [`parse_strict_tape`].
pub const MAX_JSON_DEPTH: usize = 64;

pub mod error;
pub mod json;

pub use error::{CoreError, JsonError};
pub use json::{
    canonicalize, digest_json, format_es6_number, json_into_serde, json_to_serde, parse_strict,
    parse_strict_bytes, parse_strict_tape, parse_strict_tape_bytes, sha256_hex, utf16_cmp,
    JsonTape, JsonValue, TapeNode,
};
