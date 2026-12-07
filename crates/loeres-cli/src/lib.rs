//! `loeres-cli` -- the command-line front door (RFC 064).
//!
//! A library target beside the `loeres` binary so `xtask`'s `doc-currency`
//! gate can assert the book's install snippet, usage text and `[config]`
//! defaults against the strings and numbers this crate actually carries,
//! rather than against a resemblance of them (RFC 047 §3.1, RFC 064 I6
//! item 3). `zero-bleed`'s forbidden-edge list keeps every *production*
//! crate (`loeres`, `loeres-backend-std`, `loeres-backend-static`,
//! `loeres-cluster`, `loeres-device`) from ever depending on this one; `xtask`
//! is not in that list, and reading this crate for its own gates is the same
//! role it already plays for every other published crate.
//!
//! This module tree exists for that reason alone: it is **not** a supported
//! library API. The binary is this crate's entire purpose; pre-1.0, nothing
//! here is promised to stay stable (architect review 152 §9).

pub mod cli;
pub mod read;
pub mod solve;
