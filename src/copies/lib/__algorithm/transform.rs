//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::CallCFunctionImpl_Lambda;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_64;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda;
use crate::src::copies::lib::__functional::operations::bit_or_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u8_ptr, op_eq___wrap_iter_i8_ptr_ref};
use crate::src::copies::lib::__utility::pair::pair_MachineType_Node_ptr;
use crate::src::objects::js_locale::{CanonicalUnicodeSubdivision_Lambda, IsValidVariants_Lambda, JSLocale_Variants_Lambda};
use crate::src::parsing::scanner_character_streams::Windows1252CharacterStream_ReadBlock_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::LiftoffCompiler_MostlySmallValueKindSig_MakeKinds_Lambda;
use crate::src::wasm::value_type::{ValueKind, ValueType};

#[inline]
pub unsafe fn transform_60ec(
    mut __first: *const pair_MachineType_Node_ptr,
    __last: *const pair_MachineType_Node_ptr,
    mut __result: *mut *mut Node,
    __op: CallCFunctionImpl_Lambda,
) -> *mut *mut Node {
    while __first != __last {
        *__result = CallCFunctionImpl_Lambda::call(&raw const __op, *__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_const_u8_ptr_73bb(
    mut __first: *const u8,
    __last: *const u8,
    mut __result: __wrap_iter_u8_ptr,
    __op: WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda,
) -> __wrap_iter_u8_ptr {
    while __first != __last {
        *__result.op_deref() =
            WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda::call(&raw const __op, *__first) as u8;
        __first = __first.add(1);
        __wrap_iter_u8_ptr::op_inc(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_const_u8_ptr_u16_ptr_Lambda(
    mut __first: *const u8,
    __last: *const u8,
    mut __result: *mut u16,
    __op: Windows1252CharacterStream_ReadBlock_Lambda,
) -> *mut u16 {
    while __first != __last {
        *__result = Windows1252CharacterStream_ReadBlock_Lambda::call(&raw const __op, *__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_96fb(
    mut __first: *const ValueType,
    __last: *const ValueType,
    mut __result: *mut ValueKind,
    __op: LiftoffCompiler_MostlySmallValueKindSig_MakeKinds_Lambda,
) -> *mut ValueKind {
    while __first != __last {
        *__result = LiftoffCompiler_MostlySmallValueKindSig_MakeKinds_Lambda::call(&raw const __op, *__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_3db2(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: NormalizePhaseName_Lambda_64,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() =
            NormalizePhaseName_Lambda_64::call(&raw const __op, *__first.__Cr_op_deref_const_31ed8() as u8) as i8;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_728d(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: JSLocale_Variants_Lambda,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() =
            JSLocale_Variants_Lambda::call(&raw const __op, *__first.__Cr_op_deref_const_31ed8() as u8);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_813c(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: IsValidVariants_Lambda,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() =
            IsValidVariants_Lambda::call(&raw const __op, *__first.__Cr_op_deref_const_31ed8() as u8);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_1ff2(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: CanonicalUnicodeSubdivision_Lambda,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() =
            CanonicalUnicodeSubdivision_Lambda::call(&raw const __op, *__first.__Cr_op_deref_const_31ed8() as u8) as i8;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_6d81(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: Option<unsafe fn(i8) -> i8>,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() = rt::known(__op)(*__first.__Cr_op_deref_const_31ed8());
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_3898(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: Option<unsafe fn(i32) -> i32>,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() = rt::known(__op)(*__first.__Cr_op_deref_const_31ed8() as i32) as i8;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_9533(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: Option<unsafe fn(u32) -> u32>,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() = rt::known(__op)(*__first.__Cr_op_deref_const_31ed8() as u32) as i8;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_usize_ptr_873c(
    mut __first1: *mut usize,
    __last1: *mut usize,
    mut __first2: *const usize,
    mut __result: *mut usize,
    __binary_op: bit_or_usize,
) -> *mut usize {
    while __first1 != __last1 {
        *__result = __binary_op.call(*__first1, *__first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
    __result
}
