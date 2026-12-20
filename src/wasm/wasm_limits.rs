// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-limits.h

use crate::src::common::globals::{kMaxUInt32, kSystemPointerSize};
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};

/// These constants limit the amount of *declared* memory. At runtime, memory can
/// only grow up to kV8MaxWasmMemory{32,64}Pages.
/// The spec limits are defined in
/// https://webassembly.github.io/spec/js-api/index.html#limits.
/// 4GB
pub const kSpecMaxMemory32Pages: usize = 65_536;

/// 16GB
pub const kSpecMaxMemory64Pages: usize = 262_144;

/// The following limits are imposed by V8 on WebAssembly modules.
/// The limits are agreed upon with other engines for consistency.
pub const kV8MaxWasmTypes: usize = 1_000_000;

pub const kV8MaxWasmDefinedFunctions: usize = 1_000_000;

pub const kV8MaxWasmImports: usize = 1_000_000;

pub const kV8MaxWasmExports: usize = 1_000_000;

pub const kV8MaxWasmGlobals: usize = 1_000_000;

pub const kV8MaxWasmTags: usize = 1_000_000;

pub const kV8MaxWasmDataSegments: usize = 100_000;

/// This indicates the maximum memory size our implementation supports.
/// Do not use this limit directly; use {max_mem{32,64}_pages()} instead to take
/// the spec'ed limit as well as command line flag into account.
/// Also, do not use this limit to validate declared memory, use
/// kSpecMaxMemory{32,64}Pages for that.
/// = 4 GiB
pub const kV8MaxWasmMemory32Pages: usize = if kSystemPointerSize == 4 { 32_767 } else { 65_536 };

/// = 16 GiB
pub const kV8MaxWasmMemory64Pages: usize = if kSystemPointerSize == 4 { 32_767 } else { 262_144 };

/// = 1 GiB
pub const kV8MaxWasmModuleSize: usize = 1024 * 1024 * 1024;

pub const kV8MaxWasmFunctionSize: usize = 7_654_321;

pub const kV8MaxWasmFunctionLocals: usize = 50_000;

pub const kV8MaxWasmFunctionParams: usize = 1_000;

pub const kV8MaxWasmFunctionReturns: usize = 1_000;

pub const kV8MaxWasmFunctionBrTableSize: usize = 65_520;

pub const kV8MaxWasmEffectHandlers: usize = 1_000;

/// Don't use this limit directly, but use the value of
/// v8_flags.wasm_max_table_size.
pub const kV8MaxWasmTableSize: usize = 10_000_000;

pub const kV8MaxWasmTableInitEntries: usize = 10_000_000;

pub const kV8MaxWasmTables: usize = 100_000;

pub const kV8MaxWasmMemories: usize = 100_000;

/// GC proposal.
/// LINT.IfChange(WasmMaxStructFields)
pub const kV8MaxWasmStructFields: usize = 10_000;

/// LINT.ThenChange(/test/mjsunit/wasm/large-struct.js:WasmMaxStructFields)
pub const kV8MaxRttSubtypingDepth: u32 = 63;

pub const kV8MaxWasmArrayNewFixedLength: usize = 10_000;

/// Custom-descriptors proposal.
/// TODO(403372470): Clarify exact limit values in Spec.
pub const kMaxConfigureAllStaticProperties: usize = 100_000;

pub const kMaxConfigureAllMethods: usize = 100_000;

/// Stringref proposal. This limit is not standardized yet.
pub const kV8MaxWasmStringLiterals: usize = 1_000_000;

/// Strings in import/export/name sections etc. This limit is not standardized.
/// Discussion: https://github.com/WebAssembly/design/issues/1582
pub const kV8MaxWasmStringLength: usize = 100_000_000;

const _: () = assert!(kV8MaxWasmTableSize <= 4294967295, "v8 should not exceed WebAssembly's non-web embedding limits");

const _: () = assert!(kV8MaxWasmTableInitEntries <= kV8MaxWasmTableSize, "JS-API should not exceed v8's limit");

// 64-bit platforms support the full spec'ed memory limits.
const _: () = assert!(
    kSystemPointerSize == 4
        || (kV8MaxWasmMemory32Pages == kSpecMaxMemory32Pages && kV8MaxWasmMemory64Pages == kSpecMaxMemory64Pages)
);

// The following functions are defined in wasm-engine.cc.
// Maximum number of pages we can allocate, for memory32 and memory64. This
// might be lower than the number of pages that can be declared (e.g. as
// maximum): kSpecMaxMemory{32,64}Pages.
// Even for 64-bit memory, the number of pages is still a 32-bit number for now,
// which allows for up to 128 TB memories (2**31 * 64k).
const _: () = assert!(kV8MaxWasmMemory64Pages <= kMaxUInt32 as usize);

#[inline]
pub unsafe fn max_mem32_bytes() -> usize { (max_mem32_pages() as usize).wrapping_mul(kWasmPageSize) }

#[inline]
pub unsafe fn max_mem64_bytes() -> usize { (max_mem64_pages() as usize).wrapping_mul(kWasmPageSize) }

/// The maximum memory64 size supported by our implementation, in bytes.
pub const kMaxMemory64Size: usize = kV8MaxWasmMemory64Pages * kWasmPageSize;
