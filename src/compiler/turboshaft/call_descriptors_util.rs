// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/call-descriptors-util.h

use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_Add_Arguments, builtin_BitwiseAnd_Arguments, builtin_BitwiseNot_Arguments, builtin_BitwiseOr_Arguments,
    builtin_BitwiseXor_Arguments, builtin_CheckMaglevType_Arguments, builtin_CheckTurbofanType_Arguments,
    builtin_CopyFastSmiOrObjectElements_Arguments, builtin_CreateFunctionContext_Arguments,
    builtin_Decrement_Arguments, builtin_DetachContextCell_Arguments, builtin_Divide_Arguments,
    builtin_Equal_Arguments, builtin_Exponentiate_Arguments, builtin_FastNewClosure_Arguments,
    builtin_FindOrderedHashEntry_Arguments, builtin_Float64ToString_Arguments, builtin_GreaterThanOrEqual_Arguments,
    builtin_GreaterThan_Arguments, builtin_GrowFastElements_Arguments, builtin_Increment_Arguments,
    builtin_Int32ToString_Arguments, builtin_LessThanOrEqual_Arguments, builtin_LessThan_Arguments,
    builtin_LoadIC_Arguments, builtin_LoadSuperIC_Arguments, builtin_Modulus_Arguments, builtin_Multiply_Arguments,
    builtin_Negate_Arguments, builtin_NewArgumentsElements_Arguments, builtin_NumberToString_Arguments,
    builtin_PlainPrimitiveToNumber_Arguments, builtin_SameValueNumbersOnly_Arguments, builtin_SameValue_Arguments,
    builtin_ShiftLeft_Arguments, builtin_ShiftRightLogical_Arguments, builtin_ShiftRight_Arguments,
    builtin_SmiToString_Arguments, builtin_StrictEqual_Arguments, builtin_StringAdd_NoMapCheck_Arguments,
    builtin_StringComparison_Arguments, builtin_StringEqual_Arguments, builtin_StringFastLocaleCompare_Arguments,
    builtin_StringFromCodePointAt_Arguments, builtin_StringIndexOf_Arguments, builtin_StringSubstring_Arguments,
    builtin_StringToLowerCaseIntl_Arguments, builtin_StringToNumber_Arguments, builtin_Subtract_Arguments,
    builtin_ToBoolean_Arguments, builtin_ToNumber_Arguments, builtin_ToNumeric_Arguments, builtin_ToObject_Arguments,
    builtin_ToString_Arguments, builtin_Typeof_Arguments, builtin_WasmRefFunc_Arguments,
    builtin_WeakMapLookupHashIndex_Arguments,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_Abort_Arguments, runtime_ArrayIsArray_Arguments, runtime_HasInPrototypeChain_Arguments,
    runtime_NewClosure_Arguments, runtime_StackGuardWithGap_Arguments, runtime_StringCharCodeAt_Arguments,
    runtime_StringToUpperCaseIntl_Arguments, runtime_SymbolDescriptiveString_Arguments,
    runtime_ThrowAccessedUninitializedVariable_Arguments, runtime_ThrowCalledNonCallable_Arguments,
    runtime_ThrowNotSuperConstructor_Arguments, runtime_TransitionElementsKind_Arguments,
    runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments, runtime_TryMigrateInstance_Arguments,
    runtime_WasmExternConvertAny_Arguments,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag<const I: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptorBuilder {
    pub _empty: u8,
}

impl CallDescriptorBuilder {
    #[inline]
    pub unsafe fn ArgumentsToVector_NoArguments(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: CallDescriptorBuilder_NoArguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_84e83(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Add_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Add_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a749d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_BitwiseAnd_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_BitwiseAnd_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_11346(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_BitwiseNot_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_BitwiseNot_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_6736f(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_BitwiseOr_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_BitwiseOr_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_7a55e(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_BitwiseXor_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_BitwiseXor_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e9389(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_CheckMaglevType_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_CheckMaglevType_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_5ac5a(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_CheckTurbofanType_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_CheckTurbofanType_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_4a813(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_CopyFastSmiOrObjectElements_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_CopyFastSmiOrObjectElements_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_ref_78_e07dd<const N: i32>(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_CreateFunctionContext_Arguments<N>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_CreateFunctionContext_Arguments::<N>::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_ref_78_b147b<const N: i32>(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_FindOrderedHashEntry_Arguments<N>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_FindOrderedHashEntry_Arguments::<N>::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_ref_78_dc1bb<const N: i32>(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_GrowFastElements_Arguments<N>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_GrowFastElements_Arguments::<N>::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_ref_78_2e497<const N: i32>(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_NewArgumentsElements_Arguments<N>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_NewArgumentsElements_Arguments::<N>::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_ref_78_43fc9<const N: i32>(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringComparison_Arguments<N>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringComparison_Arguments::<N>::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_2ecfe(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Decrement_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Decrement_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_3c22f(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_DetachContextCell_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_DetachContextCell_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e756b(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Divide_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Divide_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_ffb84(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Equal_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Equal_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_3f14d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Exponentiate_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Exponentiate_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_3f3bc(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_FastNewClosure_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_FastNewClosure_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_f45a6(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Float64ToString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Float64ToString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_c00be(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_GreaterThan_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_GreaterThan_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_79f93(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_GreaterThanOrEqual_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_GreaterThanOrEqual_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_ce6da(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Increment_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Increment_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e574c(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Int32ToString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Int32ToString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_caac8(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_LessThan_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_LessThan_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_98866(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_LessThanOrEqual_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_LessThanOrEqual_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_6f07e(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_LoadIC_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_LoadIC_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_d101b(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_LoadSuperIC_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_LoadSuperIC_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_1f484(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Modulus_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Modulus_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_6db57(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Multiply_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Multiply_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e8ffe(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Negate_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Negate_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_70c51(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_NumberToString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_NumberToString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e0ab9(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_PlainPrimitiveToNumber_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_PlainPrimitiveToNumber_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a9a7a(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_SameValue_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_SameValue_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_18644(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_SameValueNumbersOnly_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_SameValueNumbersOnly_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_95f10(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ShiftLeft_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ShiftLeft_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_2b2f2(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ShiftRight_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ShiftRight_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_2d466(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ShiftRightLogical_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ShiftRightLogical_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_c5655(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_SmiToString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_SmiToString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_fbf6a(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StrictEqual_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StrictEqual_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_b11c9(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringAdd_NoMapCheck_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringAdd_NoMapCheck_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_f74bb(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringEqual_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringEqual_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_aaafe(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringFastLocaleCompare_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringFastLocaleCompare_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_28957(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringFromCodePointAt_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringFromCodePointAt_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_0b63d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringIndexOf_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringIndexOf_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_c186f(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringSubstring_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringSubstring_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_93035(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringToLowerCaseIntl_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringToLowerCaseIntl_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_c62de(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_StringToNumber_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_StringToNumber_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_b6e76(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Subtract_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Subtract_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_0ef4d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ToBoolean_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ToBoolean_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a876e(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ToNumber_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ToNumber_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_b0ed1(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ToNumeric_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ToNumeric_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_5d022(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ToObject_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ToObject_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_1ce8b(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_ToString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_ToString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_9f5cc(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_Typeof_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_Typeof_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_f91da(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_WasmRefFunc_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_WasmRefFunc_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_8ca2d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const builtin_WeakMapLookupHashIndex_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        builtin_WeakMapLookupHashIndex_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_50edc(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_Abort_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_Abort_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_17d1d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_ArrayIsArray_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_ArrayIsArray_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_26ee5(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_HasInPrototypeChain_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_HasInPrototypeChain_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_3f0d9(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_NewClosure_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_NewClosure_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_fd98d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_StackGuardWithGap_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_StackGuardWithGap_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_a7e66(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_StringCharCodeAt_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_StringCharCodeAt_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_998c6(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_StringToUpperCaseIntl_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_StringToUpperCaseIntl_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_b318a(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_SymbolDescriptiveString_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_SymbolDescriptiveString_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_03d1b(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_ThrowAccessedUninitializedVariable_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_ThrowAccessedUninitializedVariable_Arguments::CollectArguments(
            args,
            ret,
            false,
            IndexTag_0 { _empty: 0 },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_20bd3(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_ThrowCalledNonCallable_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_ThrowCalledNonCallable_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_c059d(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_ThrowNotSuperConstructor_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_ThrowNotSuperConstructor_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_7d646(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_TransitionElementsKind_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_TransitionElementsKind_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_56253(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_TryMigrateInstance_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_TryMigrateInstance_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_5d961(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments::CollectArguments(
            args,
            ret,
            false,
            IndexTag_0 { _empty: 0 },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn turboshaft_ArgumentsToVector_Arguments_Arguments_ref_78_e6958(
        ret: *mut base_SmallVector_fb147<OpIndex, 8>,
        args: *const runtime_WasmExternConvertAny_Arguments,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        runtime_WasmExternConvertAny_Arguments::CollectArguments(args, ret, false, IndexTag_0 { _empty: 0 });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptorBuilder_NoArguments {
    pub _empty: u8,
}
