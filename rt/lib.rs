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
pub mod closure;
pub mod cpu;
pub mod direct;
pub mod exception;
pub mod function;
pub mod global;
pub mod guard;
#[cfg(feature = "heap")]
pub mod heap;
pub mod hint;
pub mod libc;
pub mod local;
pub mod long_double;
pub mod machine_code;
pub mod math;
pub mod mem;
pub mod object;
pub mod pointer;
pub mod ptr;
#[cfg(feature = "heap")]
mod runs;
pub mod signal;
#[cfg(feature = "heap")]
mod slabs;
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
pub use closure::*;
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
pub use pointer::{Made, MadeConst, Place, Pointer, Ptr, Text, made, made_const, plain, this};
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

#[cfg(not(feature = "raw_pointers"))]
pub use pointer::to_fill;
#[cfg(not(feature = "raw_pointers"))]
pub use pointer::ours::{
    add_overflow, addc, array_count, array_room, at_exit, at_thread_exit, atomic_add_fetch, atomic_and_fetch, atomic_compare_exchange_strong,
    atomic_compare_exchange_weak, atomic_exchange, atomic_fetch_add, atomic_fetch_add_bytes, atomic_fetch_add_pointer, atomic_fetch_and, atomic_fetch_nand,
    atomic_fetch_or, atomic_fetch_sub, atomic_fetch_sub_bytes, atomic_fetch_sub_pointer, atomic_fetch_xor, atomic_init, atomic_load, atomic_nand_fetch,
    atomic_or_fetch, atomic_set_bits, atomic_store, atomic_sub_fetch, atomic_xor_fetch, calloc, construct_array, construct_array_of_parts, construct_array_until_thrown,
    copy_bytes, destroy_array, div_wide, exception, exchange, fprintf, free, fscanf, guard, load_volatile, malloc, malloc_usable_size, member_at, memchr, memcmp, memcpy, memcpy_inline, memmove,
    memmove_inline, memset, memset_inline, mul_overflow, new_at, operator_delete, operator_delete_aligned, operator_delete_array,
    operator_delete_array_aligned, operator_new, operator_new_aligned, operator_new_aligned_nothrow, operator_new_array, operator_new_array_aligned,
    operator_new_array_aligned_nothrow, operator_new_array_nothrow, operator_new_nothrow, part, parts, printf, ptr_diff, realloc, scanf, snprintf, sprintf, sscanf, start_array, store_volatile, strlen,
    sub_overflow, subc, sync_bool_compare_and_swap, sync_val_compare_and_swap, throw, throw_plain, va_arg, va_copy, va_end, va_start, va_start_of_any, virtual_base,
};

/// C's `void`, only ever behind a pointer. It has one byte, so `p.add(n)` moves by bytes.
// Rattle's own `core::ffi::c_void` can't stand for a type parameter in its Rust dialect ("`c_void` doesn't implement `Drop`").
#[allow(non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct c_void(u8);
