//! Safe, read-only wrappers around the Windows APIs used by the application.
//!
//! This is the only crate that contains `unsafe` code. Its public functions
//! are safe to call and return typed errors.
#![cfg(windows)]

mod error;
pub mod gpu;
pub mod memory;
pub mod power;
pub mod process;
mod text;

pub use error::{Error, Result};
