// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::include::v8_local_handle::MaybeLocal_Value;
use crate::include::v8_maybe::Maybe_bool;
use crate::lib::array::array_i32_4;
use crate::src::base::macros::Use;
use crate::src::codegen::tnode::TNode_Object;
use crate::src::common::globals::{ConvertReceiverMode, CreateArgumentsType};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects};
use crate::src::copies::lib::array::{array_i8_16, array_isize_2, array_u8_16};
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeHandle_Code, MaybeHandle_GlobalDictionary};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;

#[inline(always)]
pub unsafe fn bit_cast_f64_isize(source: *const isize) -> f64 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_f64_isize(source)
}

#[inline(always)]
pub unsafe fn bit_cast_f32_i32(source: *const i32) -> f32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_f32_i32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_f32_u32(source: *const u32) -> f32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_f32_u32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_i32_f32(source: *const f32) -> i32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_i32_f32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_isize_f64(source: *const f64) -> isize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_isize_f64(source)
}

#[inline(always)]
pub unsafe fn bit_cast_isize_Handle_HeapObject(source: *const Handle_HeapObject) -> isize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_isize_Handle_HeapObject(source)
}

#[inline(always)]
pub unsafe fn bit_cast_isize_Tagged_Object(source: *const Tagged_Object) -> isize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_isize_Tagged_Object(source)
}

#[inline(always)]
pub unsafe fn bit_cast_isize_Tagged_Smi(source: *const Tagged_Smi) -> isize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_isize_Tagged_Smi(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i32_4_array_u8_16(source: *const array_u8_16) -> array_i32_4 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_array_i32_4_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_isize_2_array_u8_16(source: *const array_u8_16) -> array_isize_2 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_array_isize_2_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_i8_16_array_u8_16(source: *const array_u8_16) -> array_i8_16 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_array_i8_16_array_u8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_array_u8_16_array_i8_16(source: *const array_i8_16) -> array_u8_16 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_array_u8_16_array_i8_16(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u8_i8(source: *const i8) -> u8 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u8_i8(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u8_u8(source: *const u8) -> u8 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u8_u8(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u8_CreateArgumentsType(source: *const CreateArgumentsType) -> u8 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u8_CreateArgumentsType(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u8_EffectDimensions(source: *const EffectDimensions) -> u8 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u8_EffectDimensions(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_i8_array(source: *const [i8; 4]) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_i8_array(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_f32(source: *const f32) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_f32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_u32(source: *const u32) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_u32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_ConvertReceiverMode(source: *const ConvertReceiverMode) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_ConvertReceiverMode(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_Float32(source: *const Float32) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_Float32(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u32_OpEffects(source: *const OpEffects) -> u32 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u32_OpEffects(source)
}

#[inline(always)]
pub unsafe fn bit_cast_usize_usize(source: *const usize) -> usize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_usize_usize(source)
}

#[inline(always)]
pub unsafe fn bit_cast_usize_Float64(source: *const Float64) -> usize {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_usize_Float64(source)
}

#[inline(always)]
pub unsafe fn bit_cast_u16_u16(source: *const u16) -> u16 {
    crate::src::copies::lib::__bit::bit_cast::bit_cast_u16_u16(source)
}

impl Use {
    #[inline]
    pub unsafe fn new_u8_ptr(p1: *mut *mut u8) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Maybe_bool(p1: *mut Maybe_bool) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeLocal_Value(p1: *mut MaybeLocal_Value) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeDirectHandle_Object(p1: *mut MaybeDirectHandle_Object) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeHandle_Code(p1: *mut MaybeHandle_Code) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeHandle_GlobalDictionary(p1: *mut MaybeHandle_GlobalDictionary) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TNode_Object(p1: *mut TNode_Object) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_WasmDetectedFeatures(p1: *mut WasmDetectedFeatures) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_void_ptr(p1: *mut *mut rt::c_void) -> Self { Self { _empty: 0 } }
}

// implicit_cast<A>(x) triggers an implicit cast from {x} to type {A}. This is
// useful in situations where static_cast<A>(x) would do too much.
// Only use this for cheap-to-copy types, or use move semantics explicitly.
#[inline(always)]
pub unsafe fn implicit_cast_const_i8_ptr(x: *const i8) -> *const i8 { x }

// Return the largest multiple of m which is <= x.
#[inline]
pub unsafe fn RoundDown_i32(x: i32, m: isize) -> i32 { x & m.wrapping_neg() as i32 }

#[inline]
pub unsafe fn RoundDown_isize(x: isize, m: isize) -> isize { x & m.wrapping_neg() }

#[inline]
pub unsafe fn RoundDown_u32(x: u32, m: isize) -> u32 { x & m.wrapping_neg() as u32 }

#[inline]
pub unsafe fn RoundDown_1048576_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffff00000
}

#[inline]
pub unsafe fn RoundDown_16_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff0
}

#[inline]
pub unsafe fn RoundDown_262144_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffc0000
}

#[inline]
pub unsafe fn RoundDown_2_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffffe
}

#[inline]
pub unsafe fn RoundDown_4096_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffff000
}

#[inline]
pub unsafe fn RoundDown_4294967296_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffff00000000
}

#[inline]
pub unsafe fn RoundDown_4_i32(x: i32) -> i32 {
    // m must be a power of two.
    x & -4
}

#[inline]
pub unsafe fn RoundDown_64_i32(x: i32) -> i32 {
    // m must be a power of two.
    x & -64
}

#[inline]
pub unsafe fn RoundDown_64_u32(x: u32) -> u32 {
    // m must be a power of two.
    x & 0xffffffc0
}

#[inline]
pub unsafe fn RoundDown_64_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xffffffffffffffc0
}

#[inline]
pub unsafe fn RoundDown_8_usize(x: usize) -> usize {
    // m must be a power of two.
    x & 0xfffffffffffffff8
}

// Return the smallest multiple of m which is >= x.
#[inline]
pub unsafe fn RoundUp_i32(x: i32, m: isize) -> i32 { RoundDown_i32(x.wrapping_add((m as i32).wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_isize(x: isize, m: isize) -> isize { RoundDown_isize(x.wrapping_add(m.wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_u32(x: u32, m: isize) -> u32 { RoundDown_u32(x.wrapping_add((m as u32).wrapping_sub(1)), m) }

#[inline]
pub unsafe fn RoundUp_1048576_usize(x: usize) -> usize {
    RoundDown_1048576_usize(x.wrapping_add((1048576isize - 1) as usize))
}

#[inline]
pub unsafe fn RoundUp_16_usize(x: usize) -> usize { RoundDown_16_usize(x.wrapping_add((16isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_2_usize(x: usize) -> usize { RoundDown_2_usize(x.wrapping_add((2isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_4294967296_usize(x: usize) -> usize {
    RoundDown_4294967296_usize(x.wrapping_add((4294967296isize - 1) as usize))
}

#[inline]
pub unsafe fn RoundUp_4_i32(x: i32) -> i32 { RoundDown_4_i32(x.wrapping_add((4isize - 1) as i32)) }

#[inline]
pub unsafe fn RoundUp_64_i32(x: i32) -> i32 { RoundDown_64_i32(x.wrapping_add((64isize - 1) as i32)) }

#[inline]
pub unsafe fn RoundUp_64_u32(x: u32) -> u32 { RoundDown_64_u32(x.wrapping_add((64isize - 1) as u32)) }

#[inline]
pub unsafe fn RoundUp_64_usize(x: usize) -> usize { RoundDown_64_usize(x.wrapping_add((64isize - 1) as usize)) }

#[inline]
pub unsafe fn RoundUp_8_usize(x: usize) -> usize { RoundDown_8_usize(x.wrapping_add((8isize - 1) as usize)) }

#[inline]
pub unsafe fn IsAligned_i32_i32(value: i32, alignment: i32) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsAligned_i32_isize(value: i32, alignment: isize) -> bool {
    (value as isize & alignment.wrapping_sub(1)) == 0
}

#[inline]
pub unsafe fn IsAligned_isize_i32(value: isize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as isize) == 0
}

#[inline]
pub unsafe fn IsAligned_isize_isize(value: isize, alignment: isize) -> bool { (value & alignment.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn IsAligned_usize_i32(value: usize, alignment: i32) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}

#[inline]
pub unsafe fn IsAligned_usize_isize(value: usize, alignment: isize) -> bool {
    (value & alignment.wrapping_sub(1) as usize) == 0
}
