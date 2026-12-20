// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::float16::Float16;
use crate::src::common::simd128::Simd128;
use crate::src::handles::handles::Handle;
use crate::src::objects::objects::Object;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;

/// Memory provides an interface to 'raw' memory. It encapsulates the casts
/// that typically are needed when incompatible pointer types are used.
#[inline]
pub unsafe fn Memory<T: Copy>(addr: usize) -> *mut T { addr as *mut T }

#[inline]
pub unsafe fn base_ReadUnalignedValue_usize_28_77a81<V: Copy>(p: usize) -> V {
    let r: V = (p as *mut rt::c_void as *const V).read_unaligned();
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_array_i8_16(p: usize) -> __Cr_array_b7f31<i8, 16> {
    rt::local!(r, __Cr_array_b7f31<i8, 16>);
    rt::memcpy_inline(r as *mut rt::c_void, p as *mut rt::c_void, size_of::<__Cr_array_b7f31<i8, 16>>());
    *r
}

#[inline]
pub unsafe fn base_ReadUnalignedValue_usize_28_b9eef<V: Copy>(p: usize) -> V {
    let mut r = rt::room::<V>();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<V>());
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
pub unsafe fn ReadUnalignedValue_Handle_Object(p: usize) -> Handle<Object> {
    let mut r = Handle::<Object>::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Handle<Object>>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_Simd128(p: usize) -> Simd128 {
    let mut r = Simd128::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<Simd128>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_WasmDeoptEntry(p: usize) -> WasmDeoptEntry {
    let mut r = WasmDeoptEntry::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<WasmDeoptEntry>());
    r
}

#[inline]
pub unsafe fn ReadUnalignedValue_usize(p: *const i8) -> usize {
    base_ReadUnalignedValue_usize_28_77a81::<usize>(p as usize)
}

#[inline]
pub unsafe fn ReadUnalignedValue_Float64_i8_ptr(p: *const i8) -> Float64 { ReadUnalignedValue_Float64(p as usize) }

#[inline]
pub unsafe fn base_ReadUnalignedValue_u8_ptr_48_e18b9<V: Copy>(p: *const u8) -> V {
    base_ReadUnalignedValue_usize_28_77a81::<V>(p as usize)
}

#[inline]
pub unsafe fn base_ReadUnalignedValue_u8_ptr_48_daa27<V: Copy>(p: *const u8) -> V {
    base_ReadUnalignedValue_usize_28_b9eef::<V>(p as usize)
}

#[inline]
pub unsafe fn base_WriteUnalignedValue_usize_T_53_e5471<V: Copy>(p: usize, value: V) {
    (p as *mut rt::c_void as *mut V).write_unaligned(value);
}

#[inline]
pub unsafe fn base_WriteUnalignedValue_usize_T_53_78337<V: Copy>(p: usize, mut value: V) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<V>());
}

#[inline]
pub unsafe fn WriteUnalignedValue_i8_ptr<V: Copy>(p: *mut i8, value: V) {
    base_WriteUnalignedValue_usize_T_53_e5471::<V>(p as usize, value);
}

#[inline]
pub unsafe fn WriteUnalignedValue_Float64(p: *mut i8, value: Float64) {
    base_WriteUnalignedValue_usize_T_53_78337::<Float64>(p as usize, value);
}

#[inline]
pub unsafe fn ReadLittleEndianValue_usize<V: Copy>(p: usize) -> V { base_ReadUnalignedValue_usize_28_77a81::<V>(p) }

#[inline]
pub unsafe fn WriteLittleEndianValue_usize<V: Copy>(p: usize, value: V) {
    base_WriteUnalignedValue_usize_T_53_e5471::<V>(p, value);
}

#[inline]
pub unsafe fn ReadLittleEndianValue<V: Copy>(p: *mut V) -> V { ReadLittleEndianValue_usize::<V>(p as usize) }

#[inline]
pub unsafe fn WriteLittleEndianValue<V: Copy>(p: *mut V, value: V) {
    WriteLittleEndianValue_usize::<V>(p as usize, value);
}
