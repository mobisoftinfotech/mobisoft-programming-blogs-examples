//! # pii-core
//!
//! Detect, redact and restore PII so it never reaches an LLM.
//!
//! ```
//! use pii_core::Session;
//!
//! let mut s = Session::new();
//! let r = s.redact("Charge 4111 1111 1111 1111 and mail asha@example.com");
//! assert_eq!(r.text, "Charge [CARD_1] and mail [EMAIL_1]");
//!
//! let answer = "Done: charged [card_1], receipt sent to EMAIL_1.";
//! assert_eq!(
//!     s.restore(answer),
//!     "Done: charged 4111 1111 1111 1111, receipt sent to asha@example.com."
//! );
//! ```
//!
//! Platform code lives in the wrappers (`pii-wasm`, the Flutter bridge); this
//! crate is plain Rust with no I/O.

mod detect;
mod session;
mod types;
pub mod validate;

pub use detect::{detect, resolve_overlaps, warm_up};
pub use session::{Entity, Redaction, Session, StreamRestorer};
pub use types::{Config, Match, PiiType};
