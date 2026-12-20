//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill.h

use crate::include::cppgc::internal::caged_heap_local_data::AgeTable_Age;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::copies::lib::__algorithm::fill_n::{
    __fill_n_24c1, __fill_n_40f2, __fill_n_5f3d, __fill_n_7ce3, __fill_n_Age_ptr_isize_Age_0,
    __fill_n_BlockIndex_ptr_7847, __fill_n_OpIndex_ptr_isize_OpIndex_0, __fill_n_Type_ptr_isize_Type_0,
    __fill_n_UnalignedSlot_f32_i32_f32_0, __fill_n_UnalignedSlot_f64_i32_f64_0, __fill_n_UnalignedSlot_i16_i32_i16_0,
    __fill_n_UnalignedSlot_i32_i32_i32_0, __fill_n_UnalignedSlot_i8_i32_i8_0, __fill_n_UnalignedSlot_isize_i32_isize_0,
    __fill_n_UnalignedSlot_u16_i32_u16_0, __fill_n_UnalignedSlot_u32_i32_u32_0, __fill_n_UnalignedSlot_u8_i32_u8_0,
    __fill_n_UnalignedSlot_usize_i32_usize_0, __fill_n___wrap_iter_u8_ptr_isize_i32_0, __fill_n_bool_ptr_isize_bool_0,
    __fill_n_f32_ptr_isize_f32_0, __fill_n_f64_ptr_isize_f64_0, __fill_n_ff18, __fill_n_i16_ptr_isize_i16_0,
    __fill_n_i32_ptr_isize_i32_0, __fill_n_i8_ptr_isize_i8_0, __fill_n_isize_ptr_isize_isize_0,
    __fill_n_u16_ptr_isize_u16_0, __fill_n_u32_ptr_isize_u32_0, __fill_n_u8_ptr_isize_i32_0,
    __fill_n_u8_ptr_isize_u8_0, __fill_n_usize_ptr_isize_i32_0, __fill_n_usize_ptr_isize_usize_0,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr_ptr, __wrap_iter_u8_ptr, op_sub_Entry_ptr_ptr, op_sub_u8_ptr,
};
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize,
    UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize, op_sub, op_sub_UnalignedSlot_f32,
    op_sub_UnalignedSlot_f64, op_sub_UnalignedSlot_i16, op_sub_UnalignedSlot_i32, op_sub_UnalignedSlot_isize,
    op_sub_UnalignedSlot_u16, op_sub_UnalignedSlot_u32, op_sub_UnalignedSlot_u8, op_sub_UnalignedSlot_usize,
};
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_LastInputIndex, NfaInterpreter_u8_LastInputIndex,
};

#[inline]
pub unsafe fn __fill_bool_ptr_bool_0(__first: *mut bool, __last: *mut bool, __value: *const bool) -> *mut bool {
    __fill_n_bool_ptr_isize_bool_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_Age_ptr_Age_0(
    __first: *mut AgeTable_Age,
    __last: *mut AgeTable_Age,
    __value: *const AgeTable_Age,
) -> *mut AgeTable_Age {
    __fill_n_Age_ptr_isize_Age_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_f64_ptr_f64_0(__first: *mut f64, __last: *mut f64, __value: *const f64) -> *mut f64 {
    __fill_n_f64_ptr_isize_f64_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_f32_ptr_f32_0(__first: *mut f32, __last: *mut f32, __value: *const f32) -> *mut f32 {
    __fill_n_f32_ptr_isize_f32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_i32_ptr_i32_0(__first: *mut i32, __last: *mut i32, __value: *const i32) -> *mut i32 {
    __fill_n_i32_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_isize_ptr_isize_0(__first: *mut isize, __last: *mut isize, __value: *const isize) -> *mut isize {
    __fill_n_isize_ptr_isize_isize_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_i16_ptr_i16_0(__first: *mut i16, __last: *mut i16, __value: *const i16) -> *mut i16 {
    __fill_n_i16_ptr_isize_i16_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_i8_ptr_i8_0(__first: *mut i8, __last: *mut i8, __value: *const i8) -> *mut i8 {
    __fill_n_i8_ptr_isize_i8_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_410e(
    __first: __wrap_iter_Entry_ptr_ptr,
    __last: __wrap_iter_Entry_ptr_ptr,
    __value: *const *mut rt::c_void,
) -> __wrap_iter_Entry_ptr_ptr {
    __fill_n_5f3d(__first, op_sub_Entry_ptr_ptr(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill___wrap_iter_u8_ptr_i32_0(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __value: *const i32,
) -> __wrap_iter_u8_ptr {
    __fill_n___wrap_iter_u8_ptr_isize_i32_0(__first, op_sub_u8_ptr(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u8_ptr_i32_0(__first: *mut u8, __last: *mut u8, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u8_ptr_u8_0(__first: *mut u8, __last: *mut u8, __value: *const u8) -> *mut u8 {
    __fill_n_u8_ptr_isize_u8_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u32_ptr_u32_0(__first: *mut u32, __last: *mut u32, __value: *const u32) -> *mut u32 {
    __fill_n_u32_ptr_isize_u32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_usize_ptr_i32_0(__first: *mut usize, __last: *mut usize, __value: *const i32) -> *mut usize {
    __fill_n_usize_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_usize_ptr_usize_0(__first: *mut usize, __last: *mut usize, __value: *const usize) -> *mut usize {
    __fill_n_usize_ptr_isize_usize_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u16_ptr_u16_0(__first: *mut u16, __last: *mut u16, __value: *const u16) -> *mut u16 {
    __fill_n_u16_ptr_isize_u16_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_1a39(
    __first: *mut SourcePosition,
    __last: *mut SourcePosition,
    __value: *const SourcePosition,
) -> *mut SourcePosition {
    __fill_n_40f2(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_f64_f64_0(
    __first: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __value: *const f64,
) -> UnalignedSlot_f64 {
    __fill_n_UnalignedSlot_f64_i32_f64_0(__first, op_sub_UnalignedSlot_f64(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_f32_f32_0(
    __first: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __value: *const f32,
) -> UnalignedSlot_f32 {
    __fill_n_UnalignedSlot_f32_i32_f32_0(__first, op_sub_UnalignedSlot_f32(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_i32_i32_0(
    __first: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __value: *const i32,
) -> UnalignedSlot_i32 {
    __fill_n_UnalignedSlot_i32_i32_i32_0(__first, op_sub_UnalignedSlot_i32(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_isize_isize_0(
    __first: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __value: *const isize,
) -> UnalignedSlot_isize {
    __fill_n_UnalignedSlot_isize_i32_isize_0(__first, op_sub_UnalignedSlot_isize(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_i16_i16_0(
    __first: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __value: *const i16,
) -> UnalignedSlot_i16 {
    __fill_n_UnalignedSlot_i16_i32_i16_0(__first, op_sub_UnalignedSlot_i16(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_i8_i8_0(
    __first: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __value: *const i8,
) -> UnalignedSlot_i8 {
    __fill_n_UnalignedSlot_i8_i32_i8_0(__first, op_sub(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_u8_u8_0(
    __first: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __value: *const u8,
) -> UnalignedSlot_u8 {
    __fill_n_UnalignedSlot_u8_i32_u8_0(__first, op_sub_UnalignedSlot_u8(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_u32_u32_0(
    __first: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __value: *const u32,
) -> UnalignedSlot_u32 {
    __fill_n_UnalignedSlot_u32_i32_u32_0(__first, op_sub_UnalignedSlot_u32(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_usize_usize_0(
    __first: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __value: *const usize,
) -> UnalignedSlot_usize {
    __fill_n_UnalignedSlot_usize_i32_usize_0(__first, op_sub_UnalignedSlot_usize(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_UnalignedSlot_u16_u16_0(
    __first: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __value: *const u16,
) -> UnalignedSlot_u16 {
    __fill_n_UnalignedSlot_u16_i32_u16_0(__first, op_sub_UnalignedSlot_u16(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_34b8(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
) -> *mut InstructionOperand {
    __fill_n_ff18(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_BlockIndex_ptr_BlockIndex_0(
    __first: *mut BlockIndex,
    __last: *mut BlockIndex,
    __value: *const BlockIndex,
) -> *mut BlockIndex {
    __fill_n_BlockIndex_ptr_7847(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_OpIndex_ptr_OpIndex_0(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __value: *const OpIndex,
) -> *mut OpIndex {
    __fill_n_OpIndex_ptr_isize_OpIndex_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_Type_ptr_Type_0(__first: *mut Type, __last: *mut Type, __value: *const Type) -> *mut Type {
    __fill_n_Type_ptr_isize_Type_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_cadf(
    __first: *mut NfaInterpreter_u8_LastInputIndex,
    __last: *mut NfaInterpreter_u8_LastInputIndex,
    __value: *const NfaInterpreter_u8_LastInputIndex,
) -> *mut NfaInterpreter_u8_LastInputIndex {
    __fill_n_24c1(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_05ea(
    __first: *mut NfaInterpreter_u16_LastInputIndex,
    __last: *mut NfaInterpreter_u16_LastInputIndex,
    __value: *const NfaInterpreter_u16_LastInputIndex,
) -> *mut NfaInterpreter_u16_LastInputIndex {
    __fill_n_7ce3(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill_bool_ptr_bool(__first: *mut bool, __last: *mut bool, __value: *const bool) {
    __fill_bool_ptr_bool_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_Age_ptr_Age(__first: *mut AgeTable_Age, __last: *mut AgeTable_Age, __value: *const AgeTable_Age) {
    __fill_Age_ptr_Age_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_f64_ptr_f64(__first: *mut f64, __last: *mut f64, __value: *const f64) {
    __fill_f64_ptr_f64_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_f32_ptr_f32(__first: *mut f32, __last: *mut f32, __value: *const f32) {
    __fill_f32_ptr_f32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_i32_ptr_i32(__first: *mut i32, __last: *mut i32, __value: *const i32) {
    __fill_i32_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_isize_ptr_isize(__first: *mut isize, __last: *mut isize, __value: *const isize) {
    __fill_isize_ptr_isize_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_i16_ptr_i16(__first: *mut i16, __last: *mut i16, __value: *const i16) {
    __fill_i16_ptr_i16_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_i8_ptr_i8(__first: *mut i8, __last: *mut i8, __value: *const i8) {
    __fill_i8_ptr_i8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_78a7(
    __first: __wrap_iter_Entry_ptr_ptr,
    __last: __wrap_iter_Entry_ptr_ptr,
    __value: *const *mut rt::c_void,
) {
    __fill_410e(__first, __last, __value);
}

#[inline]
pub unsafe fn fill___wrap_iter_u8_ptr_i32(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __value: *const i32,
) {
    __fill___wrap_iter_u8_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u8_ptr_i32(__first: *mut u8, __last: *mut u8, __value: *const i32) {
    __fill_u8_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u8_ptr_u8(__first: *mut u8, __last: *mut u8, __value: *const u8) {
    __fill_u8_ptr_u8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u32_ptr_u32(__first: *mut u32, __last: *mut u32, __value: *const u32) {
    __fill_u32_ptr_u32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_usize_ptr_i32(__first: *mut usize, __last: *mut usize, __value: *const i32) {
    __fill_usize_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_usize_ptr_usize(__first: *mut usize, __last: *mut usize, __value: *const usize) {
    __fill_usize_ptr_usize_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u16_ptr_u16(__first: *mut u16, __last: *mut u16, __value: *const u16) {
    __fill_u16_ptr_u16_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_4c46(__first: *mut SourcePosition, __last: *mut SourcePosition, __value: *const SourcePosition) {
    __fill_1a39(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_f64_f64(__first: UnalignedSlot_f64, __last: UnalignedSlot_f64, __value: *const f64) {
    __fill_UnalignedSlot_f64_f64_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_f32_f32(__first: UnalignedSlot_f32, __last: UnalignedSlot_f32, __value: *const f32) {
    __fill_UnalignedSlot_f32_f32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_i32_i32(__first: UnalignedSlot_i32, __last: UnalignedSlot_i32, __value: *const i32) {
    __fill_UnalignedSlot_i32_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_isize_isize(
    __first: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __value: *const isize,
) {
    __fill_UnalignedSlot_isize_isize_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_i16_i16(__first: UnalignedSlot_i16, __last: UnalignedSlot_i16, __value: *const i16) {
    __fill_UnalignedSlot_i16_i16_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_i8_i8(__first: UnalignedSlot_i8, __last: UnalignedSlot_i8, __value: *const i8) {
    __fill_UnalignedSlot_i8_i8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_u8_u8(__first: UnalignedSlot_u8, __last: UnalignedSlot_u8, __value: *const u8) {
    __fill_UnalignedSlot_u8_u8_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_u32_u32(__first: UnalignedSlot_u32, __last: UnalignedSlot_u32, __value: *const u32) {
    __fill_UnalignedSlot_u32_u32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_usize_usize(
    __first: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __value: *const usize,
) {
    __fill_UnalignedSlot_usize_usize_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_UnalignedSlot_u16_u16(__first: UnalignedSlot_u16, __last: UnalignedSlot_u16, __value: *const u16) {
    __fill_UnalignedSlot_u16_u16_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_de63(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
) {
    __fill_34b8(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_BlockIndex_ptr_BlockIndex(
    __first: *mut BlockIndex,
    __last: *mut BlockIndex,
    __value: *const BlockIndex,
) {
    __fill_BlockIndex_ptr_BlockIndex_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_OpIndex_ptr_OpIndex(__first: *mut OpIndex, __last: *mut OpIndex, __value: *const OpIndex) {
    __fill_OpIndex_ptr_OpIndex_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_Type_ptr_Type(__first: *mut Type, __last: *mut Type, __value: *const Type) {
    __fill_Type_ptr_Type_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_98c3(
    __first: *mut NfaInterpreter_u8_LastInputIndex,
    __last: *mut NfaInterpreter_u8_LastInputIndex,
    __value: *const NfaInterpreter_u8_LastInputIndex,
) {
    __fill_cadf(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_0a2b(
    __first: *mut NfaInterpreter_u16_LastInputIndex,
    __last: *mut NfaInterpreter_u16_LastInputIndex,
    __value: *const NfaInterpreter_u16_LastInputIndex,
) {
    __fill_05ea(__first, __last, __value);
}
