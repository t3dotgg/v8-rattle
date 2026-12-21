// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::include::v8_maybe::New;
use crate::lib::array::array;
use crate::src::objects::tagged_field::{ReadUnalignedValue, WriteUnalignedValue};
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_tier::ExecutionTier;
use rt::{Place as _, Ptr, Text as _};

/// Memory provides an interface to 'raw' memory. It encapsulates the casts
/// that typically are needed when incompatible pointer types are used.
#[inline]
// DCHECK(is_aligned(addr, alignof(T)));
pub unsafe fn memory<T: Copy>(addr: usize) -> Ptr<T> { Ptr::new(addr as *mut T) }

#[inline]
pub unsafe fn read_unaligned_value<V: Copy>(p: usize) -> V {
    let r: V = Ptr::new(p as *mut rt::c_void).cast::<V>().read_unaligned();
    r
}

#[inline]
pub unsafe fn read_unaligned_value_i8(p: usize) -> array<i8, 16> {
    rt::local!(r, array<i8, 16>);
    rt::memcpy_inline(r.cast::<rt::c_void>(), Ptr::new(p as *mut rt::c_void), size_of::<array<i8, 16>>());
    *r
}

#[inline]
pub unsafe fn read_unaligned_value_3<V: Copy>(p: usize) -> V {
    let mut r = rt::room::<V>();
    rt::memcpy_inline(r.p().cast::<rt::c_void>(), Ptr::new(p as *mut rt::c_void), size_of::<V>());
    r
}

#[inline]
pub unsafe fn read_unaligned_value_2<V: Copy>(p: usize) -> V
where
    V: New,
{
    let mut r = <V as New>::new();
    rt::memcpy_inline(r.p().cast::<rt::c_void>(), Ptr::new(p as *mut rt::c_void), size_of::<V>());
    r
}

#[inline]
pub unsafe fn read_unaligned_value_execution_tier(p: usize) -> ExecutionTier {
    let mut r = ExecutionTier::None;
    r = Ptr::new(p as *mut rt::c_void).cast::<ExecutionTier>().read_unaligned();
    r
}

#[inline]
pub unsafe fn read_unaligned_value_wasm_code_kind(p: usize) -> WasmCodeKind {
    let mut r = WasmCodeKind::WasmFunction;
    r = Ptr::new(p as *mut rt::c_void).cast::<WasmCodeKind>().read_unaligned();
    r
}

#[inline]
pub unsafe fn read_unaligned_value_str_usize(p: Ptr<i8>) -> usize { read_unaligned_value(p.raw() as usize) }

#[inline]
pub unsafe fn read_unaligned_value_str_float64(p: Ptr<i8>) -> Float64 { read_unaligned_value_2(p.raw() as usize) }

rt::forward!(Ptr<i8> as ReadUnalignedValue<usize>: read_unaligned_value(p: Self) -> usize = read_unaligned_value_str_usize);
rt::forward!(Ptr<i8> as ReadUnalignedValue<Float64>: read_unaligned_value(p: Self) -> Float64 = read_unaligned_value_str_float64);

#[inline]
pub unsafe fn read_unaligned_value_str<V: Copy>(p: Ptr<u8>) -> V { read_unaligned_value(p.raw() as usize) }

#[inline]
pub unsafe fn read_unaligned_value_str_2<V: Copy>(p: Ptr<u8>) -> V { read_unaligned_value_3(p.raw() as usize) }

#[inline]
pub unsafe fn write_unaligned_value<V: Copy>(p: usize, value: V) {
    Ptr::new(p as *mut rt::c_void).cast::<V>().write_unaligned(value);
}

#[inline]
pub unsafe fn write_unaligned_value_2<V: Copy>(p: usize, mut value: V) {
    rt::memcpy_inline(Ptr::new(p as *mut rt::c_void), value.p().cast::<rt::c_void>(), size_of::<V>());
}

#[inline]
pub unsafe fn write_unaligned_value_i8<V: Copy>(p: Ptr<i8>, value: V) {
    write_unaligned_value(p.raw() as usize, value);
}

#[inline]
pub unsafe fn write_unaligned_value_i8_float64(p: Ptr<i8>, value: Float64) {
    write_unaligned_value_2(p.raw() as usize, value);
}

rt::forward!(Ptr<i8> as WriteUnalignedValue<i32>: write_unaligned_value(p: Self, value: i32) = write_unaligned_value_i8::<i32>);
rt::forward!(Ptr<i8> as WriteUnalignedValue<isize>: write_unaligned_value(p: Self, value: isize) = write_unaligned_value_i8::<isize>);
rt::forward!(Ptr<i8> as WriteUnalignedValue<usize>: write_unaligned_value(p: Self, value: usize) = write_unaligned_value_i8::<usize>);
rt::forward!(Ptr<i8> as WriteUnalignedValue<Float64>: write_unaligned_value(p: Self, value: Float64) = write_unaligned_value_i8_float64);

#[inline]
pub unsafe fn read_little_endian_value<V: Copy>(p: usize) -> V { read_unaligned_value(p) }

#[inline]
pub unsafe fn write_little_endian_value<V: Copy>(p: usize, value: V) { write_unaligned_value(p, value); }

#[inline]
pub unsafe fn read_little_endian_value_ptr<V: Copy>(p: Ptr<V>) -> V { read_little_endian_value(p.raw() as usize) }

#[inline]
pub unsafe fn write_little_endian_value_ptr<V: Copy>(p: Ptr<V>, value: V) {
    write_little_endian_value(p.raw() as usize, value);
}
