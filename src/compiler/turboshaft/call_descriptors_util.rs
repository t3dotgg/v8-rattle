// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/call-descriptors-util.h

use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turboshaft::assembler::{
    ArgumentsToVector, ArgumentsToVectorAbortArguments, ArgumentsToVectorCreateFunctionContextArguments,
    ArgumentsToVectorFindOrderedHashEntryArguments, ArgumentsToVectorNewArgumentsElementsArguments,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    AddArguments, AddArguments_10, AddArguments_11, AddArguments_12, AddArguments_13, AddArguments_14, AddArguments_15,
    AddArguments_16, AddArguments_17, AddArguments_18, AddArguments_2, AddArguments_3, AddArguments_4, AddArguments_5,
    AddArguments_6, AddArguments_7, AddArguments_8, AddArguments_9, BitwiseNotArguments, BitwiseNotArguments_2,
    BitwiseNotArguments_3, BitwiseNotArguments_4, CheckMaglevTypeArguments, CheckTurbofanTypeArguments,
    CopyFastSmiOrObjectElementsArguments, CreateFunctionContextArguments, DetachContextCellArguments,
    FastNewClosureArguments, FindOrderedHashEntryArguments, Float64ToStringArguments, GrowFastElementsArguments,
    Int32ToStringArguments, LoadICArguments, LoadSuperICArguments, NewArgumentsElementsArguments,
    NumberToStringArguments, PlainPrimitiveToNumberArguments, SameValueArguments, SameValueNumbersOnlyArguments,
    SmiToStringArguments, StringAddNoMapCheckArguments, StringComparisonArguments, StringEqualArguments,
    StringFastLocaleCompareArguments, StringFromCodePointAtArguments, StringIndexOfArguments, StringSubstringArguments,
    StringToLowerCaseIntlArguments, StringToNumberArguments, ToBooleanArguments, ToNumberArguments, ToNumericArguments,
    ToObjectArguments, ToStringArguments, TypeofArguments, WasmRefFuncArguments, WeakMapLookupHashIndexArguments,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    AbortArguments, ArrayIsArrayArguments, HasInPrototypeChainArguments, NewClosureArguments,
    StackGuardWithGapArguments, StringCharCodeAtArguments, StringToUpperCaseIntlArguments,
    SymbolDescriptiveStringArguments, ThrowAccessedUninitializedVariableArguments, ThrowCalledNonCallableArguments,
    ThrowNotSuperConstructorArguments, TransitionElementsKindArguments,
    TryMigrateInstanceAndMarkMapAsMigrationTargetArguments, TryMigrateInstanceArguments, WasmExternConvertAnyArguments,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::ArgumentsToVectorBigintUnaryOpArguments;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::runtime_call_descriptors::{BigIntUnaryOpArguments, ReThrowArguments};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag<const I: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexTag0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptorBuilder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoArguments {
    pub _empty: u8,
}

impl CallDescriptorBuilder {
    #[inline]
    pub unsafe fn arguments_to_vector_no_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: NoArguments) {
        ret.construct();
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_add_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_bitwise_and_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_2>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_bitwise_not_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<BitwiseNotArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_bitwise_or_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_3>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_bitwise_xor_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_4>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_check_maglev_type_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<CheckMaglevTypeArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_check_turbofan_type_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<CheckTurbofanTypeArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_copy_fast_smi_or_object_elements_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<CopyFastSmiOrObjectElementsArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_create_function_context_arguments<const N: i32>(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<CreateFunctionContextArguments<N>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector<const N: i32>(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<FindOrderedHashEntryArguments<N>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_grow_fast_elements_arguments<const N: i32>(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<GrowFastElementsArguments<N>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_new_arguments_elements_arguments<const N: i32>(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<NewArgumentsElementsArguments<N>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_comparison_arguments<const N: i32>(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringComparisonArguments<N>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_decrement_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<BitwiseNotArguments_2>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_detach_context_cell_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<DetachContextCellArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_divide_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_5>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_equal_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_6>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_exponentiate_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_7>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_fast_new_closure_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<FastNewClosureArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_float64_to_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<Float64ToStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_greater_than_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_8>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_greater_than_or_equal_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_9>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_increment_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<BitwiseNotArguments_3>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_int32_to_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<Int32ToStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_less_than_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_10>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_less_than_or_equal_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_11>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_load_ic_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<LoadICArguments>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_load_super_ic_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<LoadSuperICArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_modulus_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_12>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_multiply_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_13>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_negate_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<BitwiseNotArguments_4>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_number_to_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<NumberToStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_plain_primitive_to_number_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<PlainPrimitiveToNumberArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_same_value_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<SameValueArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_same_value_numbers_only_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<SameValueNumbersOnlyArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_shift_left_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_14>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_shift_right_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_15>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_shift_right_logical_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_16>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_smi_to_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<SmiToStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_strict_equal_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_17>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_add_no_map_check_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringAddNoMapCheckArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_equal_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringEqualArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_fast_locale_compare_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringFastLocaleCompareArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_from_code_point_at_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringFromCodePointAtArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_index_of_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringIndexOfArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_substring_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringSubstringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_to_lower_case_intl_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringToLowerCaseIntlArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_to_number_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringToNumberArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_subtract_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<AddArguments_18>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_to_boolean_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ToBooleanArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_to_number_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ToNumberArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_to_numeric_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ToNumericArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_to_object_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ToObjectArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_to_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ToStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_typeof_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<TypeofArguments>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_wasm_ref_func_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<WasmRefFuncArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_weak_map_lookup_hash_index_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<WeakMapLookupHashIndexArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_abort_arguments(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AbortArguments>) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_array_is_array_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ArrayIsArrayArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_has_in_prototype_chain_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<HasInPrototypeChainArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_new_closure_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<NewClosureArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_stack_guard_with_gap_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StackGuardWithGapArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_char_code_at_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringCharCodeAtArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_string_to_upper_case_intl_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<StringToUpperCaseIntlArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_symbol_descriptive_string_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<SymbolDescriptiveStringArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_throw_accessed_uninitialized_variable_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ThrowAccessedUninitializedVariableArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_throw_called_non_callable_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ThrowCalledNonCallableArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_throw_not_super_constructor_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<ThrowNotSuperConstructorArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_transition_elements_kind_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<TransitionElementsKindArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_try_migrate_instance_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<TryMigrateInstanceArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_try_migrate_instance_and_mark_map_as_migration_target_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<TryMigrateInstanceAndMarkMapAsMigrationTargetArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn arguments_to_vector_wasm_extern_convert_any_arguments(
        ret: Ptr<SmallVector<OpIndex, 8>>,
        args: Ptr<WasmExternConvertAnyArguments>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        args.collect_arguments(ret, false, IndexTag0 { _empty: 0 });
        core::mem::forget(_result);
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments>) = Self::arguments_to_vector_add_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_2>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_2>) = Self::arguments_to_vector_bitwise_and_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<BitwiseNotArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<BitwiseNotArguments>) = Self::arguments_to_vector_bitwise_not_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_3>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_3>) = Self::arguments_to_vector_bitwise_or_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_4>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_4>) = Self::arguments_to_vector_bitwise_xor_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<CopyFastSmiOrObjectElementsArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<CopyFastSmiOrObjectElementsArguments>) = Self::arguments_to_vector_copy_fast_smi_or_object_elements_arguments);

impl<const N: i32> ArgumentsToVectorCreateFunctionContextArguments<CreateFunctionContextArguments<N>>
    for CallDescriptorBuilder
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<CreateFunctionContextArguments<N>>) {
        CallDescriptorBuilder::arguments_to_vector_create_function_context_arguments::<N>(ret, args)
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVector<BitwiseNotArguments_2>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<BitwiseNotArguments_2>) = Self::arguments_to_vector_decrement_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_5>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_5>) = Self::arguments_to_vector_divide_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_6>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_6>) = Self::arguments_to_vector_equal_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_7>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_7>) = Self::arguments_to_vector_exponentiate_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorCreateFunctionContextArguments<FastNewClosureArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<FastNewClosureArguments>) = Self::arguments_to_vector_fast_new_closure_arguments);

impl<const N: i32> ArgumentsToVectorFindOrderedHashEntryArguments<FindOrderedHashEntryArguments<N>>
    for CallDescriptorBuilder
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<FindOrderedHashEntryArguments<N>>) {
        CallDescriptorBuilder::arguments_to_vector::<N>(ret, args)
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<Float64ToStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<Float64ToStringArguments>) = Self::arguments_to_vector_float64_to_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_8>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_8>) = Self::arguments_to_vector_greater_than_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_9>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_9>) = Self::arguments_to_vector_greater_than_or_equal_arguments);

impl<const N: i32> ArgumentsToVectorNewArgumentsElementsArguments<GrowFastElementsArguments<N>>
    for CallDescriptorBuilder
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<GrowFastElementsArguments<N>>) {
        CallDescriptorBuilder::arguments_to_vector_grow_fast_elements_arguments::<N>(ret, args)
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVector<BitwiseNotArguments_3>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<BitwiseNotArguments_3>) = Self::arguments_to_vector_increment_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<Int32ToStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<Int32ToStringArguments>) = Self::arguments_to_vector_int32_to_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_10>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_10>) = Self::arguments_to_vector_less_than_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_11>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_11>) = Self::arguments_to_vector_less_than_or_equal_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<LoadICArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<LoadICArguments>) = Self::arguments_to_vector_load_ic_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<LoadSuperICArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<LoadSuperICArguments>) = Self::arguments_to_vector_load_super_ic_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_12>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_12>) = Self::arguments_to_vector_modulus_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_13>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_13>) = Self::arguments_to_vector_multiply_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<BitwiseNotArguments_4>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<BitwiseNotArguments_4>) = Self::arguments_to_vector_negate_arguments);

impl<const N: i32> ArgumentsToVectorNewArgumentsElementsArguments<NewArgumentsElementsArguments<N>>
    for CallDescriptorBuilder
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<NewArgumentsElementsArguments<N>>) {
        CallDescriptorBuilder::arguments_to_vector_new_arguments_elements_arguments::<N>(ret, args)
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<NumberToStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<NumberToStringArguments>) = Self::arguments_to_vector_number_to_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<PlainPrimitiveToNumberArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<PlainPrimitiveToNumberArguments>) = Self::arguments_to_vector_plain_primitive_to_number_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<SameValueArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<SameValueArguments>) = Self::arguments_to_vector_same_value_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<SameValueNumbersOnlyArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<SameValueNumbersOnlyArguments>) = Self::arguments_to_vector_same_value_numbers_only_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_14>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_14>) = Self::arguments_to_vector_shift_left_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_15>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_15>) = Self::arguments_to_vector_shift_right_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_16>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_16>) = Self::arguments_to_vector_shift_right_logical_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<SmiToStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<SmiToStringArguments>) = Self::arguments_to_vector_smi_to_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_17>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_17>) = Self::arguments_to_vector_strict_equal_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorFindOrderedHashEntryArguments<StringAddNoMapCheckArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringAddNoMapCheckArguments>) = Self::arguments_to_vector_string_add_no_map_check_arguments);

impl<const N: i32> ArgumentsToVectorNewArgumentsElementsArguments<StringComparisonArguments<N>>
    for CallDescriptorBuilder
{
    #[inline(always)]
    unsafe fn arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringComparisonArguments<N>>) {
        CallDescriptorBuilder::arguments_to_vector_string_comparison_arguments::<N>(ret, args)
    }
}

rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<StringEqualArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringEqualArguments>) = Self::arguments_to_vector_string_equal_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<StringFastLocaleCompareArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringFastLocaleCompareArguments>) = Self::arguments_to_vector_string_fast_locale_compare_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<StringFromCodePointAtArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringFromCodePointAtArguments>) = Self::arguments_to_vector_string_from_code_point_at_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<StringIndexOfArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringIndexOfArguments>) = Self::arguments_to_vector_string_index_of_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<StringSubstringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringSubstringArguments>) = Self::arguments_to_vector_string_substring_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<StringToLowerCaseIntlArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringToLowerCaseIntlArguments>) = Self::arguments_to_vector_string_to_lower_case_intl_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<StringToNumberArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringToNumberArguments>) = Self::arguments_to_vector_string_to_number_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<AddArguments_18>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AddArguments_18>) = Self::arguments_to_vector_subtract_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<ToBooleanArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ToBooleanArguments>) = Self::arguments_to_vector_to_boolean_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<ToNumberArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ToNumberArguments>) = Self::arguments_to_vector_to_number_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVector<ToNumericArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ToNumericArguments>) = Self::arguments_to_vector_to_numeric_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorFindOrderedHashEntryArguments<ToObjectArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ToObjectArguments>) = Self::arguments_to_vector_to_object_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorCreateFunctionContextArguments<ToStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ToStringArguments>) = Self::arguments_to_vector_to_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorNewArgumentsElementsArguments<WasmRefFuncArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<WasmRefFuncArguments>) = Self::arguments_to_vector_wasm_ref_func_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorFindOrderedHashEntryArguments<WeakMapLookupHashIndexArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<WeakMapLookupHashIndexArguments>) = Self::arguments_to_vector_weak_map_lookup_hash_index_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<AbortArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<AbortArguments>) = Self::arguments_to_vector_abort_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<ArrayIsArrayArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ArrayIsArrayArguments>) = Self::arguments_to_vector_array_is_array_arguments);
#[cfg(feature = "builtins")]
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorBigintUnaryOpArguments<BigIntUnaryOpArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<BigIntUnaryOpArguments>) = Self::arguments_to_vector_bigint_unary_op_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<HasInPrototypeChainArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<HasInPrototypeChainArguments>) = Self::arguments_to_vector_has_in_prototype_chain_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<NewClosureArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<NewClosureArguments>) = Self::arguments_to_vector_new_closure_arguments);
#[cfg(feature = "builtins")]
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorBigintUnaryOpArguments<ReThrowArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ReThrowArguments>) = Self::arguments_to_vector_re_throw_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<StringCharCodeAtArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringCharCodeAtArguments>) = Self::arguments_to_vector_string_char_code_at_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<StringToUpperCaseIntlArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<StringToUpperCaseIntlArguments>) = Self::arguments_to_vector_string_to_upper_case_intl_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<SymbolDescriptiveStringArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<SymbolDescriptiveStringArguments>) = Self::arguments_to_vector_symbol_descriptive_string_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<ThrowAccessedUninitializedVariableArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ThrowAccessedUninitializedVariableArguments>) = Self::arguments_to_vector_throw_accessed_uninitialized_variable_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<ThrowCalledNonCallableArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ThrowCalledNonCallableArguments>) = Self::arguments_to_vector_throw_called_non_callable_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<ThrowNotSuperConstructorArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<ThrowNotSuperConstructorArguments>) = Self::arguments_to_vector_throw_not_super_constructor_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<TransitionElementsKindArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<TransitionElementsKindArguments>) = Self::arguments_to_vector_transition_elements_kind_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<TryMigrateInstanceArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<TryMigrateInstanceArguments>) = Self::arguments_to_vector_try_migrate_instance_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<TryMigrateInstanceAndMarkMapAsMigrationTargetArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<TryMigrateInstanceAndMarkMapAsMigrationTargetArguments>) = Self::arguments_to_vector_try_migrate_instance_and_mark_map_as_migration_target_arguments);
rt::forward!(CallDescriptorBuilder as ArgumentsToVectorAbortArguments<WasmExternConvertAnyArguments>: arguments_to_vector(ret: Ptr<SmallVector<OpIndex, 8>>, args: Ptr<WasmExternConvertAnyArguments>) = Self::arguments_to_vector_wasm_extern_convert_any_arguments);
