// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-limits.h

use crate::src::common::globals::{MAX_UINT32, SYSTEM_POINTER_SIZE};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// These constants limit the amount of *declared* memory. At runtime, memory can
/// only grow up to kV8MaxWasmMemory{32,64}Pages.
/// The spec limits are defined in
/// https://webassembly.github.io/spec/js-api/index.html#limits.
/// 4GB
pub const SPEC_MAX_MEMORY32_PAGES: usize = 65_536;

/// 16GB
pub const SPEC_MAX_MEMORY64_PAGES: usize = 262_144;

/// The following limits are imposed by V8 on WebAssembly modules.
/// The limits are agreed upon with other engines for consistency.
pub const V8_MAX_WASM_TYPES: usize = 1_000_000;

pub const V8_MAX_WASM_DEFINED_FUNCTIONS: usize = 1_000_000;

pub const V8_MAX_WASM_IMPORTS: usize = 1_000_000;

pub const V8_MAX_WASM_EXPORTS: usize = 1_000_000;

pub const V8_MAX_WASM_GLOBALS: usize = 1_000_000;

pub const V8_MAX_WASM_TAGS: usize = 1_000_000;

pub const V8_MAX_WASM_DATA_SEGMENTS: usize = 100_000;

/// This indicates the maximum memory size our implementation supports.
/// Do not use this limit directly; use {max_mem{32,64}_pages()} instead to take
/// the spec'ed limit as well as command line flag into account.
/// Also, do not use this limit to validate declared memory, use
/// kSpecMaxMemory{32,64}Pages for that.
/// = 4 GiB
pub const V8_MAX_WASM_MEMORY32_PAGES: usize = if SYSTEM_POINTER_SIZE == 4 { 32_767 } else { 65_536 };

/// = 16 GiB
pub const V8_MAX_WASM_MEMORY64_PAGES: usize = if SYSTEM_POINTER_SIZE == 4 { 32_767 } else { 262_144 };

/// = 1 GiB
pub const V8_MAX_WASM_MODULE_SIZE: usize = 1024 * 1024 * 1024;

pub const V8_MAX_WASM_FUNCTION_SIZE: usize = 7_654_321;

pub const V8_MAX_WASM_FUNCTION_LOCALS: usize = 50_000;

pub const V8_MAX_WASM_FUNCTION_PARAMS: usize = 1_000;

pub const V8_MAX_WASM_FUNCTION_RETURNS: usize = 1_000;

pub const V8_MAX_WASM_FUNCTION_BR_TABLE_SIZE: usize = 65_520;

pub const V8_MAX_WASM_EFFECT_HANDLERS: usize = 1_000;

/// Don't use this limit directly, but use the value of
/// v8_flags.wasm_max_table_size.
pub const V8_MAX_WASM_TABLE_SIZE: usize = 10_000_000;

pub const V8_MAX_WASM_TABLE_INIT_ENTRIES: usize = 10_000_000;

pub const V8_MAX_WASM_TABLES: usize = 100_000;

pub const V8_MAX_WASM_MEMORIES: usize = 100_000;

/// GC proposal.
/// LINT.IfChange(WasmMaxStructFields)
pub const V8_MAX_WASM_STRUCT_FIELDS: usize = 10_000;

/// LINT.ThenChange(/test/mjsunit/wasm/large-struct.js:WasmMaxStructFields)
pub const V8_MAX_RTT_SUBTYPING_DEPTH: u32 = 63;

pub const V8_MAX_WASM_ARRAY_NEW_FIXED_LENGTH: usize = 10_000;

/// Custom-descriptors proposal.
/// TODO(403372470): Clarify exact limit values in Spec.
pub const MAX_CONFIGURE_ALL_STATIC_PROPERTIES: usize = 100_000;

pub const MAX_CONFIGURE_ALL_METHODS: usize = 100_000;

/// Stringref proposal. This limit is not standardized yet.
pub const V8_MAX_WASM_STRING_LITERALS: usize = 1_000_000;

/// Strings in import/export/name sections etc. This limit is not standardized.
/// Discussion: https://github.com/WebAssembly/design/issues/1582
pub const V8_MAX_WASM_STRING_LENGTH: usize = 100_000_000;

const _: () =
    assert!(V8_MAX_WASM_TABLE_SIZE <= 4294967295, "v8 should not exceed WebAssembly's non-web embedding limits");

const _: () = assert!(V8_MAX_WASM_TABLE_INIT_ENTRIES <= V8_MAX_WASM_TABLE_SIZE, "JS-API should not exceed v8's limit");

// 64-bit platforms support the full spec'ed memory limits.
const _: () = assert!(
    SYSTEM_POINTER_SIZE == 4
        || (V8_MAX_WASM_MEMORY32_PAGES == SPEC_MAX_MEMORY32_PAGES
            && V8_MAX_WASM_MEMORY64_PAGES == SPEC_MAX_MEMORY64_PAGES)
);

// The following functions are defined in wasm-engine.cc.
// Maximum number of pages we can allocate, for memory32 and memory64. This
// might be lower than the number of pages that can be declared (e.g. as
// maximum): kSpecMaxMemory{32,64}Pages.
// Even for 64-bit memory, the number of pages is still a 32-bit number for now,
// which allows for up to 128 TB memories (2**31 * 64k).
const _: () = assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize);

#[inline]
pub unsafe fn max_mem32_bytes() -> usize { (max_mem32_pages() as usize).wrapping_mul(WASM_PAGE_SIZE) }

#[inline]
pub unsafe fn max_mem64_bytes() -> usize { (max_mem64_pages() as usize).wrapping_mul(WASM_PAGE_SIZE) }

/// The maximum memory64 size supported by our implementation, in bytes.
pub const MAX_MEMORY64_SIZE: usize = V8_MAX_WASM_MEMORY64_PAGES * WASM_PAGE_SIZE;
