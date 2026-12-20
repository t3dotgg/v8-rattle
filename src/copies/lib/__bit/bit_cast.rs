// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_cast.h

use crate::lib::array::array_i32_4;
use crate::src::common::globals::{ConvertReceiverMode, CreateArgumentsType};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects};
use crate::src::copies::lib::array::{array_i8_16, array_isize_2, array_u8_16};
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::utils::boxed_float::{Float32, Float64};

#[inline]
pub unsafe fn bit_cast_f64_isize(__from: *const isize) -> f64 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_f32_i32(__from: *const i32) -> f32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_f32_u32(__from: *const u32) -> f32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_i32_f32(__from: *const f32) -> i32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_isize_f64(__from: *const f64) -> isize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_isize_Handle_HeapObject(__from: *const Handle_HeapObject) -> isize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_isize_Tagged_Object(__from: *const Tagged_Object) -> isize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_isize_Tagged_Smi(__from: *const Tagged_Smi) -> isize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i32_4_array_u8_16(__from: *const array_u8_16) -> array_i32_4 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_isize_2_array_u8_16(__from: *const array_u8_16) -> array_isize_2 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_u8_16(__from: *const array_u8_16) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_u8_16_array_i8_16(__from: *const array_i8_16) -> array_u8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u8_i8(__from: *const i8) -> u8 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u8_u8(__from: *const u8) -> u8 { *__from }

#[inline]
pub unsafe fn bit_cast_u8_CreateArgumentsType(__from: *const CreateArgumentsType) -> u8 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u8_EffectDimensions(__from: *const EffectDimensions) -> u8 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_i8_array(__from: *const [i8; 4]) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_f32(__from: *const f32) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_u32(__from: *const u32) -> u32 { *__from }

#[inline]
pub unsafe fn bit_cast_u32_ConvertReceiverMode(__from: *const ConvertReceiverMode) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_Float32(__from: *const Float32) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_OpEffects(__from: *const OpEffects) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_usize_usize(__from: *const usize) -> usize { *__from }

#[inline]
pub unsafe fn bit_cast_usize_Float64(__from: *const Float64) -> usize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u16_u16(__from: *const u16) -> u16 { *__from }
