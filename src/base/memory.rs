// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::lib::__atomic::atomic::atomic_u32;
use crate::src::base::float16::Float16;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::array::array_i8_16;
use crate::src::debug::debug_scope_info::{DebugVariableEntry, ScopeRecord};
use crate::src::handles::handles::{Handle_HeapNumber, Handle_Object};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode_Kind};
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_tier::ExecutionTier;

// Memory provides an interface to 'raw' memory. It encapsulates the casts
// that typically are needed when incompatible pointer types are used.
#[inline]
pub unsafe fn Memory_f32(addr: usize) -> *mut f32 { addr as *mut f32 }

#[inline]
pub unsafe fn Memory_i32(addr: usize) -> *mut i32 { addr as *mut i32 }

#[inline]
pub unsafe fn Memory_isize(addr: usize) -> *mut isize { addr as *mut isize }

#[inline]
pub unsafe fn Memory_i16(addr: usize) -> *mut i16 { addr as *mut i16 }

#[inline]
pub unsafe fn Memory_i8(addr: usize) -> *mut i8 { addr as *mut i8 }

#[inline]
pub unsafe fn Memory_atomic_u32_ptr(addr: usize) -> *mut *mut atomic_u32 { addr as *mut *mut atomic_u32 }

#[inline]
pub unsafe fn Memory_u8_ptr(addr: usize) -> *mut *mut u8 { addr as *mut *mut u8 }

#[inline]
pub unsafe fn Memory_u8(addr: usize) -> *mut u8 { addr as *mut u8 }

#[inline]
pub unsafe fn Memory_u32(addr: usize) -> *mut u32 { addr as *mut u32 }

#[inline]
pub unsafe fn Memory_usize(addr: usize) -> *mut usize { addr as *mut usize }

#[inline]
pub unsafe fn Memory_u16(addr: usize) -> *mut u16 { addr as *mut u16 }

#[inline]
pub unsafe fn Memory_NativeModule_ptr(addr: usize) -> *mut *mut NativeModule { addr as *mut *mut NativeModule }

#[inline]
pub unsafe fn ReadUnalignedValue_f64(p: usize) -> f64 {
    let r: f64 = (p as *mut rt::c_void as *const f64).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_f32(p: usize) -> f32 {
    let r: f32 = (p as *mut rt::c_void as *const f32).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_i32(p: usize) -> i32 {
    let r: i32 = (p as *mut rt::c_void as *const i32).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_isize(p: usize) -> isize {
    let r: isize = (p as *mut rt::c_void as *const isize).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_i16(p: usize) -> i16 {
    let r: i16 = (p as *mut rt::c_void as *const i16).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_i8(p: usize) -> i8 {
    let r: i8 = (p as *mut rt::c_void as *const i8).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_array_i8_16(p: usize) -> array_i8_16 {
    rt::large!(r, array_i8_16);
    rt::memcpy_inline(r as *mut rt::c_void, p as *mut rt::c_void, size_of::<array_i8_16>());
    *r
}

#[inline]
pub unsafe fn ReadUnalignedValue_atomic_u32_ptr(p: usize) -> *mut atomic_u32 {
    let r: *mut atomic_u32 = (p as *mut rt::c_void as *const *mut atomic_u32).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_u8(p: usize) -> u8 {
    let r: u8 = (p as *mut rt::c_void as *const u8).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_u32(p: usize) -> u32 {
    let r: u32 = (p as *mut rt::c_void as *const u32).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_usize(p: usize) -> usize {
    let r: usize = (p as *mut rt::c_void as *const usize).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_u16(p: usize) -> u16 {
    let r: u16 = (p as *mut rt::c_void as *const u16).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_JSDispatchHandle(p: usize) -> JSDispatchHandle {
    let mut r = rt::room!(JSDispatchHandle);
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<JSDispatchHandle>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_DebugVariableEntry(p: usize) -> DebugVariableEntry {
    let mut r = rt::room!(DebugVariableEntry);
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<DebugVariableEntry>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_ScopeRecord(p: usize) -> ScopeRecord {
    let mut r = rt::room!(ScopeRecord);
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<ScopeRecord>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Float16(p: usize) -> Float16 {
    let mut r = Float16::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Float16>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Float32(p: usize) -> Float32 {
    let mut r = Float32::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Float32>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Float64(p: usize) -> Float64 {
    let mut r = Float64::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Float64>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Handle_Object(p: usize) -> Handle_Object {
    let mut r = Handle_Object::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Handle_Object>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Simd128(p: usize) -> Simd128 {
    let mut r = Simd128::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Simd128>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_ExecutionTier(p: usize) -> ExecutionTier {
    let r: ExecutionTier = (p as *mut rt::c_void as *const ExecutionTier).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Kind(p: usize) -> WasmCode_Kind {
    let r: WasmCode_Kind = (p as *mut rt::c_void as *const WasmCode_Kind).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_WasmDeoptEntry(p: usize) -> WasmDeoptEntry {
    let mut r = WasmDeoptEntry::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<WasmDeoptEntry>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_usize_i8_ptr(p: *const i8) -> usize { ReadUnalignedValue_usize(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_Float64_i8_ptr(p: *const i8) -> Float64 { ReadUnalignedValue_Float64(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_i32_u8_ptr(p: *const u8) -> i32 { ReadUnalignedValue_i32(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_u32_u8_ptr(p: *const u8) -> u32 { ReadUnalignedValue_u32(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_usize_u8_ptr(p: *const u8) -> usize { ReadUnalignedValue_usize(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_u16_u8_ptr(p: *const u8) -> u16 { ReadUnalignedValue_u16(p as usize) }

#[inline]
pub unsafe fn ReadUnalignedValue_DebugVariableEntry_u8_ptr(p: *const u8) -> DebugVariableEntry {
    ReadUnalignedValue_DebugVariableEntry(p as usize)
}

#[inline]
pub unsafe fn ReadUnalignedValue_ScopeRecord_u8_ptr(p: *const u8) -> ScopeRecord {
    ReadUnalignedValue_ScopeRecord(p as usize)
}

#[inline]
pub unsafe fn WriteUnalignedValue_f64(p: usize, value: f64) {
    (p as *mut rt::c_void as *mut f64).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_f32(p: usize, value: f32) {
    (p as *mut rt::c_void as *mut f32).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_i32(p: usize, value: i32) {
    (p as *mut rt::c_void as *mut i32).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_isize(p: usize, value: isize) {
    (p as *mut rt::c_void as *mut isize).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_i16(p: usize, value: i16) {
    (p as *mut rt::c_void as *mut i16).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_i8(p: usize, value: i8) { (p as *mut rt::c_void as *mut i8).write_unaligned(value); }

#[inline]
pub unsafe fn WriteUnalignedValue_atomic_u32_ptr(p: usize, value: *mut atomic_u32) {
    (p as *mut rt::c_void as *mut *mut atomic_u32).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_u8_ptr(p: usize, value: *mut u8) {
    (p as *mut rt::c_void as *mut *mut u8).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_u8(p: usize, value: u8) { (p as *mut rt::c_void as *mut u8).write_unaligned(value); }

#[inline]
pub unsafe fn WriteUnalignedValue_u32(p: usize, value: u32) {
    (p as *mut rt::c_void as *mut u32).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_usize(p: usize, value: usize) {
    (p as *mut rt::c_void as *mut usize).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_u16(p: usize, value: u16) {
    (p as *mut rt::c_void as *mut u16).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_DebugVariableEntry(p: usize, mut value: DebugVariableEntry) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<DebugVariableEntry>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_ScopeRecord(p: usize, mut value: ScopeRecord) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<ScopeRecord>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Float16(p: usize, mut value: Float16) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Float16>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Float32(p: usize, mut value: Float32) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Float32>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Float64(p: usize, mut value: Float64) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Float64>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Handle_HeapNumber(p: usize, mut value: Handle_HeapNumber) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Handle_HeapNumber>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Handle_Object(p: usize, mut value: Handle_Object) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Handle_Object>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_Simd128(p: usize, mut value: Simd128) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<Simd128>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_ExecutionTier(p: usize, value: ExecutionTier) {
    (p as *mut rt::c_void as *mut ExecutionTier).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_Kind(p: usize, value: WasmCode_Kind) {
    (p as *mut rt::c_void as *mut WasmCode_Kind).write_unaligned(value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_i32_i8_ptr(p: *mut i8, value: i32) { WriteUnalignedValue_i32(p as usize, value); }

#[inline]
pub unsafe fn WriteUnalignedValue_isize_i8_ptr(p: *mut i8, value: isize) {
    WriteUnalignedValue_isize(p as usize, value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_usize_i8_ptr(p: *mut i8, value: usize) {
    WriteUnalignedValue_usize(p as usize, value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_Float64_i8_ptr(p: *mut i8, value: Float64) {
    WriteUnalignedValue_Float64(p as usize, value);
}

#[inline]
pub unsafe fn ReadLittleEndianValue_u8(p: usize) -> u8 { ReadUnalignedValue_u8(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_u32(p: usize) -> u32 { ReadUnalignedValue_u32(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_usize(p: usize) -> usize { ReadUnalignedValue_usize(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_u16(p: usize) -> u16 { ReadUnalignedValue_u16(p) }

#[inline]
pub unsafe fn WriteLittleEndianValue_u32(p: usize, value: u32) { WriteUnalignedValue_u32(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_usize(p: usize, value: usize) { WriteUnalignedValue_usize(p, value); }
