//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::__functional::function::__policy_storage;
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{TNode_Code, TNode_Context, TNode_IntPtrT, TNode_TaggedIndex, TNode_UintPtrT};
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

#[inline]
pub unsafe fn swap_c79e(__x: *mut *mut unique_ptr_CodeAssemblerLabel, __y: *mut *mut unique_ptr_CodeAssemblerLabel) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Block_ptr(__x: *mut *mut unique_ptr_Block, __y: *mut *mut unique_ptr_Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Handler_ptr(__x: *mut *mut unique_ptr_Handler, __y: *mut *mut unique_ptr_Handler) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MachineRepresentation_ptr(
    __x: *mut *mut MachineRepresentation,
    __y: *mut *mut MachineRepresentation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_d11ee(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Context>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_Context>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TNode_IntPtrT(__x: *mut TNode_IntPtrT, __y: *mut TNode_IntPtrT) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_f9cd0(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> TNode_TaggedIndex>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> TNode_TaggedIndex>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TNode_UintPtrT(__x: *mut TNode_UintPtrT, __y: *mut TNode_UintPtrT) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CodeAssemblerLabel_ptr_ptr(
    __x: *mut *mut *mut CodeAssemblerLabel,
    __y: *mut *mut *mut CodeAssemblerLabel,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_beda5(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Code)>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut TNode_Code)>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
