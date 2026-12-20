// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::array::array;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_tier::ExecutionTier;

/// Memory provides an interface to 'raw' memory. It encapsulates the casts
/// that typically are needed when incompatible pointer types are used.
#[inline]
pub unsafe fn memory<T: Copy>(addr: usize) -> *mut T { addr as *mut T }

#[inline]
pub unsafe fn read_unaligned_value<V: Copy>(p: usize) -> V {
    let r: V = (p as *mut rt::c_void as *const V).read_unaligned();
    r
}

#[inline]
pub unsafe fn read_unaligned_value_i8(p: usize) -> array<i8, 16> {
    rt::local!(r, array<i8, 16>);
    rt::memcpy_inline(r as *mut rt::c_void, p as *mut rt::c_void, size_of::<array<i8, 16>>());
    *r
}

#[inline]
pub unsafe fn read_unaligned_value_2<V: Copy>(p: usize) -> V {
    let mut r = rt::room::<V>();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<V>());
    r
}

#[inline]
pub unsafe fn read_unaligned_value_3<V: Copy>(p: usize) -> V
where
    V: New,
{
    let mut r = <V as New>::new();
    rt::memcpy_inline(&raw mut r as *mut rt::c_void, p as *mut rt::c_void, size_of::<V>());
    r
}

#[inline]
pub unsafe fn read_unaligned_value_execution_tier(p: usize) -> ExecutionTier {
    let mut r = ExecutionTier::None;
    r = (p as *mut rt::c_void as *const ExecutionTier).read_unaligned();
    r
}

#[inline]
pub unsafe fn read_unaligned_value_wasm_code_kind(p: usize) -> WasmCodeKind {
    let mut r = WasmCodeKind::WasmFunction;
    r = (p as *mut rt::c_void as *const WasmCodeKind).read_unaligned();
    r
}

pub trait ReadUnalignedValue<V>: Sized {
    unsafe fn read_unaligned_value(p: *const i8) -> V;
}

#[inline]
pub unsafe fn read_unaligned_value_str_usize(p: *const i8) -> usize { read_unaligned_value::<usize>(p as usize) }

#[inline]
pub unsafe fn read_unaligned_value_str_float64(p: *const i8) -> Float64 {
    read_unaligned_value_3::<Float64>(p as usize)
}

impl ReadUnalignedValue<usize> for *const i8 {
    #[inline(always)]
    unsafe fn read_unaligned_value(p: Self) -> usize { read_unaligned_value_str_usize(p) }
}

impl ReadUnalignedValue<Float64> for *const i8 {
    #[inline(always)]
    unsafe fn read_unaligned_value(p: Self) -> Float64 { read_unaligned_value_str_float64(p) }
}

#[inline]
pub unsafe fn read_unaligned_value_str<V: Copy>(p: *const u8) -> V { read_unaligned_value::<V>(p as usize) }

#[inline]
pub unsafe fn read_unaligned_value_str_2<V: Copy>(p: *const u8) -> V { read_unaligned_value_2::<V>(p as usize) }

#[inline]
pub unsafe fn write_unaligned_value<V: Copy>(p: usize, value: V) {
    (p as *mut rt::c_void as *mut V).write_unaligned(value);
}

#[inline]
pub unsafe fn write_unaligned_value_2<V: Copy>(p: usize, mut value: V) {
    rt::memcpy_inline(p as *mut rt::c_void, &raw mut value as *const rt::c_void, size_of::<V>());
}

#[inline]
pub unsafe fn write_unaligned_value_i8<V: Copy>(p: *mut i8, value: V) { write_unaligned_value::<V>(p as usize, value); }

#[inline]
pub unsafe fn write_unaligned_value_i8_float64(p: *mut i8, value: Float64) {
    write_unaligned_value_2::<Float64>(p as usize, value);
}

#[inline]
pub unsafe fn read_little_endian_value<V: Copy>(p: usize) -> V { read_unaligned_value::<V>(p) }

#[inline]
pub unsafe fn write_little_endian_value<V: Copy>(p: usize, value: V) { write_unaligned_value::<V>(p, value); }

#[inline]
pub unsafe fn read_little_endian_value_ptr<V: Copy>(p: *mut V) -> V { read_little_endian_value::<V>(p as usize) }

#[inline]
pub unsafe fn write_little_endian_value_ptr<V: Copy>(p: *mut V, value: V) {
    write_little_endian_value::<V>(p as usize, value);
}
