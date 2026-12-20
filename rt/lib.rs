//! `rt`: what code that `tools/cpp2rt` wrote calls. Most of it are the things that C++ or clang have and Rust doesn't.
//!
//! The crate has the same meaning in Rattle and in rustc. Where the two need different code, it depends on the feature `rattle`,
//! which `tools/rsbuild.sh` sets. Nearly all functions are `unsafe` in fact, whether they say so or not: nothing is checked that C++ doesn't
//! check.

// Rattle takes `plain.rt` and `lanes.rt`.
#[cfg_attr(not(feature = "rattle"), path = "lanes_rustc.rs")]
mod lanes;
#[cfg_attr(not(feature = "rattle"), path = "plain_rustc.rs")]
mod plain;

pub mod alloc;
pub mod arith;
pub mod atomic;
pub mod bits;
pub mod border;
pub mod cast;
pub mod cpu;
pub mod direct;
pub mod exception;
pub mod function;
pub mod global;
pub mod guard;
pub mod hint;
pub mod libc;
pub mod local;
pub mod long_double;
pub mod machine_code;
pub mod math;
pub mod mem;
pub mod object;
pub mod ptr;
pub mod signal;
#[cfg(feature = "swap")]
pub mod swap;
pub mod text;
#[cfg(not(feature = "swap"))]
pub mod thread;
// Its C is in tools/debug, which a finished program doesn't have.
#[cfg(feature = "trace")]
pub mod trace;
pub mod translated;
pub mod type_info;
pub mod types;
pub mod va;
pub mod vector;
#[cfg_attr(not(feature = "rattle"), path = "x86_rustc.rs")]
pub mod x86;
pub mod zap;

pub use alloc::*;
pub use arith::*;
pub use atomic::*;
pub use bits::*;
pub use border::*;
pub use cast::*;
pub use cpu::*;
pub use exception::*;
pub use function::*;
pub use global::*;
pub use guard::*;
pub use hint::*;
pub use local::*;
pub use long_double::*;
pub use machine_code::*;
pub use mem::*;
pub use object::*;
pub use ptr::*;
pub use signal::*;
pub use text::*;
#[cfg(not(feature = "swap"))]
pub use thread::*;
#[cfg(feature = "trace")]
pub use trace::*;
pub use translated::*;
pub use type_info::*;
pub use types::*;
pub use va::*;
pub use vector::Vector;

pub use libc::{environ, errno, stderr, stdin, stdout};

/// C's `void`, only ever behind a pointer. It has one byte, so `p.add(n)` moves by bytes.
// Rattle's own `core::ffi::c_void` can't stand for a type parameter in its Rust dialect ("`c_void` doesn't implement `Drop`").
#[allow(non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct c_void(u8);
