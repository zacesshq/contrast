//! Check the colour contrast of terminal themes.
//!
//! ```
//! use zacess_contrast::{Rules, grade, parse};
//!
//! let kitty = b"foreground #f5f5f5\nbackground #121212\ncolor1 #ffa79b\n";
//! for scheme in parse("theme.conf", kitty, None).unwrap() {
//!     let report = grade("theme.conf", &scheme, &Rules::default()).unwrap();
//!     assert!(!report.failed());
//! }
//! ```
pub use zacess_contrast_core as colour;

pub mod cli;
pub mod formats;
pub mod grade;
pub mod report;
pub mod rules;
pub mod scheme;

pub use formats::parse;
pub use grade::{Check, Group, Measure, Report, Status, grade};
pub use rules::{Level, Rules};
pub use scheme::{Format, Scheme, Surface};

// runs the README examples as tests to keep the published docs true
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
