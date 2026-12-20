//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::pair;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::CallCFunctionImpl_Lambda;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_64;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda;
use crate::src::copies::lib::__functional::operations::bit_or_usize;
use crate::src::objects::js_locale::{CanonicalUnicodeSubdivision_Lambda, IsValidVariants_Lambda, JSLocale_Variants_Lambda};
use crate::src::parsing::scanner_character_streams::Windows1252CharacterStream_ReadBlock_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::LiftoffCompiler_MostlySmallValueKindSig_MakeKinds_Lambda;
use crate::src::wasm::value_type::{ValueKind, ValueType};

#[inline]
pub unsafe fn transform_60ec(
    mut __first: *const pair<MachineType, *mut Node>,
    __last: *const pair<MachineType, *mut Node>,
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
    mut __result: __wrap_iter<*mut u8>,
    __op: WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda,
) -> __wrap_iter<*mut u8> {
    while __first != __last {
        *__result.op_deref() =
            WasmShuffleAnalyzer_ShuffleWindow_ReadShifted_Lambda::call(&raw const __op, *__first) as u8;
        __first = __first.add(1);
        __wrap_iter::<*mut u8>::__Cr_op_inc_0be8d(&raw mut __result);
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
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: NormalizePhaseName_Lambda_64,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = NormalizePhaseName_Lambda_64::call(&raw const __op, *__first.op_deref() as u8) as i8;
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_728d(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: JSLocale_Variants_Lambda,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = JSLocale_Variants_Lambda::call(&raw const __op, *__first.op_deref() as u8);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_813c(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: IsValidVariants_Lambda,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = IsValidVariants_Lambda::call(&raw const __op, *__first.op_deref() as u8);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_1ff2(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: CanonicalUnicodeSubdivision_Lambda,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() =
            CanonicalUnicodeSubdivision_Lambda::call(&raw const __op, *__first.op_deref() as u8) as i8;
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_6d81(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: Option<unsafe fn(i8) -> i8>,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = rt::known(__op)(*__first.op_deref());
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_9533(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: Option<unsafe fn(u32) -> u32>,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = rt::known(__op)(*__first.op_deref() as u32) as i8;
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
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
