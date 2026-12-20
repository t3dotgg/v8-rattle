// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use std::marker::PhantomData;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::optional::optional;
use crate::lib::tuple::{
    TupleArray, TupleArrayType, TupleBinOpRegisterRepresentation, TupleBinOpStructType,
    TupleLoadOpKindRegisterRepresentation, TupleLoadOpKindWriteBarrierKind, TupleNameRefWeakHomomorphicFixedArrayRef,
    TupleSimd128LaneMemoryOpMode, TupleStructTypeBool, TupleStructTypeCheckForNull,
    TupleTransitionAndStoreArrayElementOpKind, TupleUsizeNameRef, TupleValueTypeSharedFlagAtomicMemoryOrder,
    get_copy_0_3, get_copy_0_5, get_copy_0_6, get_copy_0_tuple, get_copy_1_3, get_copy_1_5, get_copy_1_6,
    get_copy_1_tuple, get_copy_2_2, get_copy_2_5, get_copy_2_6, get_copy_2_tuple, get_copy_3_2, get_copy_3_4,
    get_copy_3_tuple, get_copy_4_2, get_copy_4_tuple, get_copy_5, get_copy_array, get_copy_tuple_3, get_copy_tuple_4,
    get_copy_tuple_5, get_copy_tuple_6, get_copy_tuple_8, tuple, tuple_0, tuple_1, tuple_1_3, tuple_1_4, tuple_1_5,
    tuple_1_6, tuple_4, tuple_5, tuple_6,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5, integer_sequence_7,
};
use crate::src::base::hashing;
use crate::src::base::flags::{CheckMapsFlags, Flags};
use crate::src::base::hashing::{HashValueWithCStr, hash};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag, StrongAlias};
use crate::src::base::template_utils::GetOperation;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType,
};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::linkage::{CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::simplified_operator::GrowFastElementsMode;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, FastHashBlockIndex, FastHashOpIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind, ComparisonOpKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, EffectHandler, FastApiCallParameters,
    FastHashEffectHandler, FastHashSwitchOpCase, FastHashTSCallDescriptor, FindOrderedHashEntryOpKind,
    FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind, GenericUnopOpKind, JSStackCheckOpKind,
    LaneKind, LoadOpKind, NewArrayOpKind, NumericKind, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Opcode,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind, SameValueOpMode, SelectOpImplementation, ShiftOpKind,
    Simd128BinopOpKind, Simd128ExtractLaneOpKind, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOpTransformKind, Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind,
    Simd128ShuffleOpKind, Simd128SplatOpKind, Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind,
    Simd256BinopOpKind, Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind,
    Simd256TernaryOpKind, Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind, StringComparisonOpKind,
    StringToCaseIntlOpKind, StructSetOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind, Word32PairBinopOpKind, Word64AddSub128BinopOpKind,
    Word64MulWideOpKind, WordBinopDeoptOnOverflowOpKind, WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::{FastHashType, Type};
use crate::src::compiler::wasm_compiler_definitions::CheckForNull;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::{
    TupleAbortReason, TupleAllocationType, TupleArgumentsLengthOpKind, TupleAtomicWord32PairOpKind,
    TupleBigIntBinopOpKind, TupleBigIntComparisonOpKind, TupleBigIntUnaryOpKind, TupleBoolTrapId, TupleCheckForNull,
    TupleComparisonOpKind, TupleConvertOpKind, TupleConvertReceiverMode, TupleCreateArgumentsType,
    TupleDoubleArrayMinMaxOpKind, TupleElementsKind, TupleExternalPointerTagRange, TupleFindOrderedHashEntryOpKind,
    TupleFloatBinopOpKind, TupleFloatUnaryOpKind, TupleFrameConstantOpKind, TupleGenericBinopOpKind,
    TupleGenericUnopOpKind, TupleGrowFastElementsMode, TupleJSPrimitiveKind, TupleJSStackCheckOpKind,
    TupleLazyDeoptOnThrow, TupleLoadOpKind, TupleNewArrayOpKind, TupleNumericKind,
    TupleObjectConversionLazyDeoptOnThrow, TupleObjectIsOpKind, TupleOverflowCheckedBinopOpKind,
    TupleOverflowCheckedUnaryOpKind, TupleRootIndex, TupleSameValueOpMode, TupleSharedFlag, TupleShiftOpKind,
    TupleSimd128BinopOpKind, TupleSimd128ExtractLaneOpKind, TupleSimd128ReduceOpKind, TupleSimd128ReplaceLaneOpKind,
    TupleSimd128ShiftOpKind, TupleSimd128ShuffleOpKind, TupleSimd128SplatOpKind, TupleSimd128TernaryOpKind,
    TupleSimd128TestOpKind, TupleSimd128UnaryOpKind, TupleSimd256BinopOpKind, TupleSimd256ShiftOpKind,
    TupleSimd256SplatOpKind, TupleSimd256TernaryOpKind, TupleSimd256UnaryOpKind, TupleSimd256UnpackOpKind,
    TupleStackCheckKind, TupleStringAtOpKind, TupleStringComparisonOpKind, TupleStringToCaseIntlOpKind,
    TupleStructType, TupleUntaggedKind, TupleUntaggedKind_2, TupleValueTypeTrapId, TupleWord32PairBinopOpKind,
    TupleWord64AddSub128BinopOpKind, TupleWord64MulWideOpKind, TupleWordBinopOpKind, TupleWordUnaryOpKind,
    get_copy_abort_reason, get_copy_allocation_type_0, get_copy_allocation_type_1, get_copy_arguments_length_op_kind_0,
    get_copy_arguments_length_op_kind_1, get_copy_atomic_word32_pair_op_kind_0, get_copy_atomic_word32_pair_op_kind_1,
    get_copy_bigint_binop_op_kind, get_copy_bigint_comparison_op_kind, get_copy_bigint_unary_op_kind,
    get_copy_bool_trap_id_0, get_copy_bool_trap_id_1, get_copy_check_for_null_0, get_copy_check_for_null_1,
    get_copy_comparison_op_kind_0, get_copy_comparison_op_kind_1, get_copy_convert_op_kind_0,
    get_copy_convert_op_kind_1, get_copy_convert_receiver_mode, get_copy_create_arguments_type_0,
    get_copy_create_arguments_type_1, get_copy_double_array_min_max_op_kind, get_copy_elements_kind,
    get_copy_external_pointer_tag_range, get_copy_find_ordered_hash_entry_op_kind, get_copy_float_binop_op_kind_0,
    get_copy_float_binop_op_kind_1, get_copy_float_unary_op_kind_0, get_copy_float_unary_op_kind_1,
    get_copy_frame_constant_op_kind, get_copy_generic_binop_op_kind_0, get_copy_generic_binop_op_kind_1,
    get_copy_generic_unop_op_kind_0, get_copy_generic_unop_op_kind_1, get_copy_grow_fast_elements_mode_0,
    get_copy_grow_fast_elements_mode_1, get_copy_js_primitive_kind_0, get_copy_js_primitive_kind_1,
    get_copy_js_stack_check_op_kind, get_copy_load_op_kind_0_memory_representation,
    get_copy_load_op_kind_0_simd128_load_pair_deinterleave_op_kind, get_copy_load_op_kind_1_memory_representation,
    get_copy_load_op_kind_1_simd128_load_pair_deinterleave_op_kind, get_copy_load_op_kind_2, get_copy_load_op_kind_3,
    get_copy_load_op_kind_4, get_copy_load_op_kind_5, get_copy_load_op_kind_6, get_copy_load_op_kind_7,
    get_copy_new_array_op_kind_0, get_copy_new_array_op_kind_1, get_copy_numeric_kind_0, get_copy_numeric_kind_1,
    get_copy_object_conversion_0_lazy_deopt_on_throw, get_copy_object_conversion_1, get_copy_object_is_op_kind_0,
    get_copy_object_is_op_kind_1, get_copy_overflow_checked_binop_op_kind_0, get_copy_overflow_checked_binop_op_kind_1,
    get_copy_overflow_checked_unary_op_kind_0, get_copy_overflow_checked_unary_op_kind_1, get_copy_root_index,
    get_copy_same_value_op_mode, get_copy_shared_flag_0, get_copy_shared_flag_1, get_copy_shift_op_kind_0,
    get_copy_shift_op_kind_1, get_copy_simd128_binop_op_kind, get_copy_simd128_extract_lane_op_kind_0,
    get_copy_simd128_extract_lane_op_kind_1, get_copy_simd128_reduce_op_kind, get_copy_simd128_replace_lane_op_kind_0,
    get_copy_simd128_replace_lane_op_kind_1, get_copy_simd128_shift_op_kind, get_copy_simd128_shuffle_op_kind_0,
    get_copy_simd128_shuffle_op_kind_1, get_copy_simd128_splat_op_kind, get_copy_simd128_ternary_op_kind,
    get_copy_simd128_test_op_kind, get_copy_simd128_unary_op_kind, get_copy_simd256_binop_op_kind,
    get_copy_simd256_shift_op_kind, get_copy_simd256_splat_op_kind, get_copy_simd256_ternary_op_kind,
    get_copy_simd256_unary_op_kind, get_copy_simd256_unpack_op_kind, get_copy_stack_check_kind,
    get_copy_string_at_op_kind, get_copy_string_comparison_op_kind, get_copy_string_to_case_intl_op_kind_0,
    get_copy_string_to_case_intl_op_kind_1, get_copy_struct_type_0_i32, get_copy_struct_type_0_struct_type,
    get_copy_struct_type_1_i32, get_copy_struct_type_1_struct_type, get_copy_struct_type_2, get_copy_struct_type_3,
    get_copy_struct_type_4, get_copy_struct_type_5, get_copy_struct_type_6, get_copy_untagged_kind_0,
    get_copy_untagged_kind_0_2, get_copy_untagged_kind_1, get_copy_untagged_kind_1_2, get_copy_value_type_0_trap_id,
    get_copy_value_type_1, get_copy_word32_pair_binop_op_kind, get_copy_word64_add_sub128_binop_op_kind,
    get_copy_word64_mul_wide_op_kind, get_copy_word_binop_op_kind_0, get_copy_word_binop_op_kind_1,
    get_copy_word_unary_op_kind_0, get_copy_word_unary_op_kind_1,
};
use crate::src::copies::lib::utility::{integer_sequence_6, integer_sequence_8};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::map::Map;
use crate::src::objects::objects::ObjectConversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::zone::zone_compact_set::ZoneCompactSet;

// fast_hash_combine() / fast_hash_value() produce a bad but very fast to
// compute hash, intended for hash-tables and only usable for data that is
// sufficiently random already and has high variance in their low bits.

#[inline(always)]
pub unsafe fn fast_hash_combine() -> usize { 0 }

#[inline(always)]
pub unsafe fn fast_hash_combine_with_acc(acc: usize, value: usize) -> usize {
    17usize.wrapping_mul(acc).wrapping_add(value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> fast_hash<T> {
    #[inline]
    pub unsafe fn call(self, v: T) -> usize
    where
        hash<T>: hashing::Call<T, ()>,
    {
        <hash<T> as hashing::Call<T, ()>>::call(rt::zeroed::<hash<T>>(), v)
    }

    #[inline]
    pub unsafe fn call_2<U: Copy>(self, v: T) -> usize
    where
        T: HashValueWithCStr<U>,
    {
        rt::zeroed::<hash<T>>().call_3::<U>(v)
    }

    #[inline]
    pub unsafe fn call_3(self, v: *const T) -> usize
    where
        hash<T>: hashing::Call<*const T, ()>,
    {
        <hash<T> as hashing::Call<*const T, ()>>::call(rt::zeroed::<hash<T>>(), v)
    }

    #[inline]
    pub unsafe fn call_4(self, v: *const T) -> usize { rt::zeroed::<hash<T>>().call_7(v) }
}

impl fast_hash<i32> {
    #[inline]
    pub unsafe fn call_i32(self, v: i32) -> usize { rt::zeroed!(hash<i32>).call_i32(v) }

    #[inline]
    pub unsafe fn call_trap_id(self, v: TrapId) -> usize { v as usize }
}

impl fast_hash<u8> {
    #[inline]
    pub unsafe fn call_u8(self, v: u8) -> usize { rt::zeroed!(hash<u8>).call_u8(v) }

    #[inline]
    pub unsafe fn call_atomic_memory_order(self, v: AtomicMemoryOrder) -> usize { v as usize }
}

impl fast_hash<AbortReason> {
    #[inline]
    pub unsafe fn call_abort_reason(self, v: AbortReason) -> usize { v as usize }
}

impl fast_hash<AllocationAlignment> {
    #[inline]
    pub unsafe fn call_allocation_alignment(self, v: AllocationAlignment) -> usize { v as usize }
}

impl fast_hash<AllocationType> {
    #[inline]
    pub unsafe fn call_allocation_type(self, v: AllocationType) -> usize { v as usize }
}

impl fast_hash<BranchHint> {
    #[inline]
    pub unsafe fn call_branch_hint(self, v: BranchHint) -> usize { v as usize }
}

impl fast_hash<usize> {
    #[inline]
    pub unsafe fn call_code_entrypoint_tag(self, v: CodeEntrypointTag) -> usize { v }
}

impl fast_hash<ConvertReceiverMode> {
    #[inline]
    pub unsafe fn call_convert_receiver_mode(self, v: ConvertReceiverMode) -> usize { v as usize }
}

impl fast_hash<CreateArgumentsType> {
    #[inline]
    pub unsafe fn call_create_arguments_type(self, v: CreateArgumentsType) -> usize { v as usize }
}

impl fast_hash<ElementsKind> {
    #[inline]
    pub unsafe fn call_elements_kind(self, v: ElementsKind) -> usize { v as usize }
}

impl fast_hash<u32> {
    #[inline]
    pub unsafe fn call_5(self, v: u32) -> usize { v as usize }
}

impl fast_hash<ObjectConversion> {
    #[inline]
    pub unsafe fn call_object_conversion(self, v: ObjectConversion) -> usize { v as usize }
}

impl fast_hash<RootIndex> {
    #[inline]
    pub unsafe fn call_root_index(self, v: RootIndex) -> usize { v as usize }
}

impl fast_hash<CppHeapPointerTagRange> {
    #[inline]
    pub unsafe fn call_5(self, v: CppHeapPointerTagRange) -> usize {
        rt::zeroed!(hash<CppHeapPointerTagRange>).call_8(v)
    }
}

impl fast_hash<u16> {
    #[inline]
    pub unsafe fn call_trusted_pointer_tag(self, v: TrustedPointerTag) -> usize { v as usize }
}

impl fast_hash<CallDescriptorKind> {
    #[inline]
    pub unsafe fn call_call_descriptor_kind(self, v: CallDescriptorKind) -> usize { v as usize }
}

impl fast_hash<CheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn call_check_for_minus_zero_mode(self, v: CheckForMinusZeroMode) -> usize { v as usize }
}

impl fast_hash<CheckForNull> {
    #[inline]
    pub unsafe fn call_check_for_null(self, v: CheckForNull) -> usize { v as usize }
}

impl fast_hash<GrowFastElementsMode> {
    #[inline]
    pub unsafe fn call_grow_fast_elements_mode(self, v: GrowFastElementsMode) -> usize { v as usize }
}

impl fast_hash<MemoryAccessKind> {
    #[inline]
    pub unsafe fn call_memory_access_kind(self, v: MemoryAccessKind) -> usize { v as usize }
}

impl fast_hash<StackCheckKind> {
    #[inline]
    pub unsafe fn call_stack_check_kind(self, v: StackCheckKind) -> usize { v as usize }
}

impl fast_hash<WriteBarrierKind> {
    #[inline]
    pub unsafe fn call_write_barrier_kind(self, v: WriteBarrierKind) -> usize { v as usize }
}

impl fast_hash<ArgumentsLengthOpKind> {
    #[inline]
    pub unsafe fn call_arguments_length_op_kind(self, v: ArgumentsLengthOpKind) -> usize { v as usize }
}

impl fast_hash<ArraySetOpKind> {
    #[inline]
    pub unsafe fn call_array_set_op_kind(self, v: ArraySetOpKind) -> usize { v as usize }
}

impl fast_hash<AtomicRMWOpBinOp> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: AtomicRMWOpBinOp) -> usize { v as usize }
}

impl fast_hash<AtomicWord32PairOpKind> {
    #[inline]
    pub unsafe fn call_atomic_word32_pair_op_kind(self, v: AtomicWord32PairOpKind) -> usize { v as usize }
}

impl fast_hash<BigIntBinopOpKind> {
    #[inline]
    pub unsafe fn call_bigint_binop_op_kind(self, v: BigIntBinopOpKind) -> usize { v as usize }
}

impl fast_hash<BigIntComparisonOpKind> {
    #[inline]
    pub unsafe fn call_bigint_comparison_op_kind(self, v: BigIntComparisonOpKind) -> usize { v as usize }
}

impl fast_hash<BigIntUnaryOpKind> {
    #[inline]
    pub unsafe fn call_bigint_unary_op_kind(self, v: BigIntUnaryOpKind) -> usize { v as usize }
}

impl fast_hash<ChangeOpAssumption> {
    #[inline]
    pub unsafe fn call_change_op_assumption(self, v: ChangeOpAssumption) -> usize { v as usize }
}

impl fast_hash<ChangeOpKind> {
    #[inline]
    pub unsafe fn call_change_op_kind(self, v: ChangeOpKind) -> usize { v as usize }
}

impl fast_hash<ChangeOrDeoptOpKind> {
    #[inline]
    pub unsafe fn call_change_or_deopt_op_kind(self, v: ChangeOrDeoptOpKind) -> usize { v as usize }
}

impl fast_hash<ComparisonOpKind> {
    #[inline]
    pub unsafe fn call_comparison_op_kind(self, v: ComparisonOpKind) -> usize { v as usize }
}

impl fast_hash<ConvertJSPrimitiveToUntaggedOpInputAssumptions> {
    #[inline]
    pub unsafe fn call_input_assumptions(self, v: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> usize {
        v as usize
    }
}

impl fast_hash<ConvertJSPrimitiveToUntaggedOpUntaggedKind> {
    #[inline]
    pub unsafe fn call_untagged_kind(self, v: ConvertJSPrimitiveToUntaggedOpUntaggedKind) -> usize { v as usize }
}

impl fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> {
    #[inline]
    pub unsafe fn call_js_primitive_kind(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind) -> usize {
        v as usize
    }
}

impl fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind> {
    #[inline]
    pub unsafe fn call_untagged_kind(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind) -> usize { v as usize }
}

impl fast_hash<ConvertOpKind> {
    #[inline]
    pub unsafe fn call_convert_op_kind(self, v: ConvertOpKind) -> usize { v as usize }
}

impl fast_hash<ConvertUntaggedToJSPrimitiveOpInputInterpretation> {
    #[inline]
    pub unsafe fn call_input_interpretation(self, v: ConvertUntaggedToJSPrimitiveOpInputInterpretation) -> usize {
        v as usize
    }
}

impl fast_hash<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind> {
    #[inline]
    pub unsafe fn call_js_primitive_kind(self, v: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind) -> usize { v as usize }
}

impl fast_hash<ConvertWordToSmiOrDeoptOpInputInterpretation> {
    #[inline]
    pub unsafe fn call_input_interpretation(self, v: ConvertWordToSmiOrDeoptOpInputInterpretation) -> usize {
        v as usize
    }
}

impl fast_hash<DoubleArrayMinMaxOpKind> {
    #[inline]
    pub unsafe fn call_double_array_min_max_op_kind(self, v: DoubleArrayMinMaxOpKind) -> usize { v as usize }
}

impl fast_hash<FindOrderedHashEntryOpKind> {
    #[inline]
    pub unsafe fn call_find_ordered_hash_entry_op_kind(self, v: FindOrderedHashEntryOpKind) -> usize { v as usize }
}

impl fast_hash<FloatBinopOpKind> {
    #[inline]
    pub unsafe fn call_float_binop_op_kind(self, v: FloatBinopOpKind) -> usize { v as usize }
}

impl fast_hash<FloatUnaryOpKind> {
    #[inline]
    pub unsafe fn call_float_unary_op_kind(self, v: FloatUnaryOpKind) -> usize { v as usize }
}

impl fast_hash<FrameConstantOpKind> {
    #[inline]
    pub unsafe fn call_frame_constant_op_kind(self, v: FrameConstantOpKind) -> usize { v as usize }
}

impl fast_hash<GenericBinopOpKind> {
    #[inline]
    pub unsafe fn call_generic_binop_op_kind(self, v: GenericBinopOpKind) -> usize { v as usize }
}

impl fast_hash<GenericUnopOpKind> {
    #[inline]
    pub unsafe fn call_generic_unop_op_kind(self, v: GenericUnopOpKind) -> usize { v as usize }
}

impl fast_hash<JSStackCheckOpKind> {
    #[inline]
    pub unsafe fn call_js_stack_check_op_kind(self, v: JSStackCheckOpKind) -> usize { v as usize }
}

impl fast_hash<NewArrayOpKind> {
    #[inline]
    pub unsafe fn call_new_array_op_kind(self, v: NewArrayOpKind) -> usize { v as usize }
}

impl fast_hash<NumericKind> {
    #[inline]
    pub unsafe fn call_numeric_kind(self, v: NumericKind) -> usize { v as usize }
}

impl fast_hash<ObjectIsOpInputAssumptions> {
    #[inline]
    pub unsafe fn call_input_assumptions(self, v: ObjectIsOpInputAssumptions) -> usize { v as usize }
}

impl fast_hash<ObjectIsOpKind> {
    #[inline]
    pub unsafe fn call_object_is_op_kind(self, v: ObjectIsOpKind) -> usize { v as usize }
}

impl fast_hash<Opcode> {
    #[inline]
    pub unsafe fn call_opcode(self, v: Opcode) -> usize { v as usize }
}

impl fast_hash<OverflowCheckedBinopOpKind> {
    #[inline]
    pub unsafe fn call_overflow_checked_binop_op_kind(self, v: OverflowCheckedBinopOpKind) -> usize { v as usize }
}

impl fast_hash<OverflowCheckedUnaryOpKind> {
    #[inline]
    pub unsafe fn call_overflow_checked_unary_op_kind(self, v: OverflowCheckedUnaryOpKind) -> usize { v as usize }
}

impl fast_hash<SameValueOpMode> {
    #[inline]
    pub unsafe fn call_same_value_op_mode(self, v: SameValueOpMode) -> usize { v as usize }
}

impl fast_hash<SelectOpImplementation> {
    #[inline]
    pub unsafe fn call_select_op_implementation(self, v: SelectOpImplementation) -> usize { v as usize }
}

impl fast_hash<ShiftOpKind> {
    #[inline]
    pub unsafe fn call_shift_op_kind(self, v: ShiftOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128BinopOpKind> {
    #[inline]
    pub unsafe fn call_simd128_binop_op_kind(self, v: Simd128BinopOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128ExtractLaneOpKind> {
    #[inline]
    pub unsafe fn call_simd128_extract_lane_op_kind(self, v: Simd128ExtractLaneOpKind) -> usize { v as usize }
}

impl fast_hash<LaneKind> {
    #[inline]
    pub unsafe fn call_lane_kind(self, v: LaneKind) -> usize { v as usize }
}

impl fast_hash<Simd128LaneMemoryOpMode> {
    #[inline]
    pub unsafe fn call_simd128_lane_memory_op_mode(self, v: Simd128LaneMemoryOpMode) -> usize { v as usize }
}

impl fast_hash<Simd128LoadPairDeinterleaveOpKind> {
    #[inline]
    pub unsafe fn call_simd128_load_pair_deinterleave_op_kind(self, v: Simd128LoadPairDeinterleaveOpKind) -> usize {
        v as usize
    }
}

impl fast_hash<Simd128LoadTransformOpTransformKind> {
    #[inline]
    pub unsafe fn call_transform_kind(self, v: Simd128LoadTransformOpTransformKind) -> usize { v as usize }
}

impl fast_hash<Simd128ReduceOpKind> {
    #[inline]
    pub unsafe fn call_simd128_reduce_op_kind(self, v: Simd128ReduceOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128ReplaceLaneOpKind> {
    #[inline]
    pub unsafe fn call_simd128_replace_lane_op_kind(self, v: Simd128ReplaceLaneOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128ShiftOpKind> {
    #[inline]
    pub unsafe fn call_simd128_shift_op_kind(self, v: Simd128ShiftOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128ShuffleOpKind> {
    #[inline]
    pub unsafe fn call_simd128_shuffle_op_kind(self, v: Simd128ShuffleOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128SplatOpKind> {
    #[inline]
    pub unsafe fn call_simd128_splat_op_kind(self, v: Simd128SplatOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128TernaryOpKind> {
    #[inline]
    pub unsafe fn call_simd128_ternary_op_kind(self, v: Simd128TernaryOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128TestOpKind> {
    #[inline]
    pub unsafe fn call_simd128_test_op_kind(self, v: Simd128TestOpKind) -> usize { v as usize }
}

impl fast_hash<Simd128UnaryOpKind> {
    #[inline]
    pub unsafe fn call_simd128_unary_op_kind(self, v: Simd128UnaryOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256BinopOpKind> {
    #[inline]
    pub unsafe fn call_simd256_binop_op_kind(self, v: Simd256BinopOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256LoadTransformOpTransformKind> {
    #[inline]
    pub unsafe fn call_transform_kind(self, v: Simd256LoadTransformOpTransformKind) -> usize { v as usize }
}

impl fast_hash<Simd256ShiftOpKind> {
    #[inline]
    pub unsafe fn call_simd256_shift_op_kind(self, v: Simd256ShiftOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256SplatOpKind> {
    #[inline]
    pub unsafe fn call_simd256_splat_op_kind(self, v: Simd256SplatOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256TernaryOpKind> {
    #[inline]
    pub unsafe fn call_simd256_ternary_op_kind(self, v: Simd256TernaryOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256UnaryOpKind> {
    #[inline]
    pub unsafe fn call_simd256_unary_op_kind(self, v: Simd256UnaryOpKind) -> usize { v as usize }
}

impl fast_hash<Simd256UnpackOpKind> {
    #[inline]
    pub unsafe fn call_simd256_unpack_op_kind(self, v: Simd256UnpackOpKind) -> usize { v as usize }
}

impl fast_hash<StringAtOpKind> {
    #[inline]
    pub unsafe fn call_string_at_op_kind(self, v: StringAtOpKind) -> usize { v as usize }
}

impl fast_hash<StringComparisonOpKind> {
    #[inline]
    pub unsafe fn call_string_comparison_op_kind(self, v: StringComparisonOpKind) -> usize { v as usize }
}

impl fast_hash<StringToCaseIntlOpKind> {
    #[inline]
    pub unsafe fn call_string_to_case_intl_op_kind(self, v: StringToCaseIntlOpKind) -> usize { v as usize }
}

impl fast_hash<StructSetOpKind> {
    #[inline]
    pub unsafe fn call_struct_set_op_kind(self, v: StructSetOpKind) -> usize { v as usize }
}

impl fast_hash<TaggedBitcastOpKind> {
    #[inline]
    pub unsafe fn call_tagged_bitcast_op_kind(self, v: TaggedBitcastOpKind) -> usize { v as usize }
}

impl fast_hash<TransitionAndStoreArrayElementOpKind> {
    #[inline]
    pub unsafe fn call_transition_and_store_array_element_op_kind(
        self,
        v: TransitionAndStoreArrayElementOpKind,
    ) -> usize {
        v as usize
    }
}

impl fast_hash<TruncateJSPrimitiveToUntaggedOpInputAssumptions> {
    #[inline]
    pub unsafe fn call_input_assumptions(self, v: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> usize {
        v as usize
    }
}

impl fast_hash<TruncateJSPrimitiveToUntaggedOpUntaggedKind> {
    #[inline]
    pub unsafe fn call_untagged_kind(self, v: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize { v as usize }
}

impl fast_hash<TryChangeOpKind> {
    #[inline]
    pub unsafe fn call_try_change_op_kind(self, v: TryChangeOpKind) -> usize { v as usize }
}

impl fast_hash<Word32PairBinopOpKind> {
    #[inline]
    pub unsafe fn call_word32_pair_binop_op_kind(self, v: Word32PairBinopOpKind) -> usize { v as usize }
}

impl fast_hash<Word64AddSub128BinopOpKind> {
    #[inline]
    pub unsafe fn call_word64_add_sub128_binop_op_kind(self, v: Word64AddSub128BinopOpKind) -> usize { v as usize }
}

impl fast_hash<Word64MulWideOpKind> {
    #[inline]
    pub unsafe fn call_word64_mul_wide_op_kind(self, v: Word64MulWideOpKind) -> usize { v as usize }
}

impl fast_hash<WordBinopDeoptOnOverflowOpKind> {
    #[inline]
    pub unsafe fn call_word_binop_deopt_on_overflow_op_kind(self, v: WordBinopDeoptOnOverflowOpKind) -> usize {
        v as usize
    }
}

impl fast_hash<WordBinopOpKind> {
    #[inline]
    pub unsafe fn call_word_binop_op_kind(self, v: WordBinopOpKind) -> usize { v as usize }
}

impl fast_hash<WordUnaryOpKind> {
    #[inline]
    pub unsafe fn call_word_unary_op_kind(self, v: WordUnaryOpKind) -> usize { v as usize }
}

impl<T: Copy> Call<T, (), ()> for fast_hash<T>
where
    hash<T>: hashing::Call<T, ()>,
{
    #[inline(always)]
    unsafe fn call(this: Self, v: T) -> usize { fast_hash::<T>::call(this, v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashOptional {
    pub _empty: u8,
}

impl FastHashOptional {
    #[inline]
    pub unsafe fn call(self, v: *const optional<u8>) -> usize {
        if (*v).base.base.base.base.base.has_value() {
            (rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(*optional::deref(v)) << 1).wrapping_add(1)
        } else {
            0
        }
    }
}

rt::forward!(FastHashOptional as Call<*const optional<u8>, (), ()>: call(this: Self, v: *const optional<u8>) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashTuple<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type FastHashTupleSwitchOpCase = FastHashTuple<tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>>;

pub type FastHashTupleMapRef = FastHashTuple<tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>>;

pub type FastHashTupleBinOp = FastHashTuple<tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>>;

pub type FastHashTupleBlock = FastHashTuple<tuple<*mut Block, *mut Block, Vector<EffectHandler>>>;

pub type FastHashTupleChangeOpKind =
    FastHashTuple<tuple_4<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>>;

pub type FastHashTupleJSPrimitiveKindUntaggedKind = FastHashTuple<
    tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
>;

pub type FastHashTupleJSPrimitiveKindRegisterRepresentation = FastHashTuple<
    tuple_4<
        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        CheckForMinusZeroMode,
    >,
>;

pub type FastHashTupleWordBinopDeoptOnOverflowOpKind =
    FastHashTuple<tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>>;

impl FastHashTuple<tuple_0> {
    #[inline]
    pub unsafe fn call(self, v: tuple_0) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_0<usize>)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: tuple_0, p2: integer_sequence_0<usize>) -> usize { fast_hash_combine() }
}

impl FastHashTuple<TupleBoolTrapId> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleBoolTrapId) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBoolTrapId, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_bool_trap_id(*get_copy_bool_trap_id_0(v), *get_copy_bool_trap_id_1(v))
    }
}

impl<T: Copy> FastHashTuple<T> {
    #[inline]
    pub unsafe fn call_tuple_2<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        V: Call<U, (), ()>,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_0_2::<U, V>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy, V: Copy, W: Copy>(self, v: *const T) -> usize
    where
        hash<V>: hashing::Call<V, ()>,
        U: HashValueWithCStr<W>,
        *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
    {
        self.impl_2_ptr::<U, V, W>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_5<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        hash<V>: hashing::Call<V, ()>,
        hash<U>: hashing::Call<U, ()>,
        *const T: Get<U, V> + Get_2<V, U>,
    {
        self.impl_2_tuple::<U, V>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple<U: Copy>(self, v: *const T) -> usize
    where
        hash<U>: hashing::Call<*const U, ()>,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_0::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_tuple_3<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        U: HashValueWithCStr<V>,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_0_3::<U, V>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_0_2<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        V: Call<U, (), ()>,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_value::<_, V, (), ()>(*<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_2_ptr<U: Copy, V: Copy, W: Copy>(self, v: *const T, p2: integer_sequence_2<usize>) -> usize
    where
        hash<V>: hashing::Call<V, ()>,
        U: HashValueWithCStr<W>,
        *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
    {
        fast_hash_combine_with_value_with_arg_ptr::<U, V, W>(
            *<*const T as GetTsCallDescriptor<U, V>>::get(v),
            *<*const T as GetTsCallDescriptor_2<V, U>>::get(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_2_tuple<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_2<usize>) -> usize
    where
        hash<V>: hashing::Call<V, ()>,
        hash<U>: hashing::Call<U, ()>,
        *const T: Get<U, V> + Get_2<V, U>,
    {
        fast_hash_combine_with_value_with_arg::<_, _, fast_hash<V>, fast_hash<U>, _, _>(
            *<*const T as Get<U, V>>::get(v),
            *<*const T as Get_2<V, U>>::get(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_0<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        hash<U>: hashing::Call<*const U, ()>,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_value_3::<U>(<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_0_3<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        U: HashValueWithCStr<V>,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_value_4::<_, V>(*<*const T as GetOperation<*const U, U>>::get(v))
    }
}

impl<T: Copy> FastHashTuple<tuple_1<*const T>> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_1<*const T>) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_1<*const T>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_4(*get_copy_tuple_4(v))
    }
}

impl FastHashTuple<tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>> {
    #[inline]
    pub unsafe fn call_register_representation(
        self,
        v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
    ) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_fast_api_call_parameters(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleArrayType> {
    #[inline]
    pub unsafe fn call_bool(self, v: *const TupleArrayType) -> usize {
        self.impl_bool(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bool(self, v: *const TupleArrayType, p2: integer_sequence_4<usize>) -> usize {
        fast_hash_combine_with_value_array_type(
            *get_copy_0_3(v),
            *get_copy_1_3(v),
            get_copy_2_tuple(v),
            get_copy_3_2(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_6<T, U, V, W, CheckForNull, X>) -> usize
    where
        Self: ImplStructType<T, U, V, W, X>,
    {
        <Self as ImplStructType<T, U, V, W, X>>::impl_(self, v, rt::zeroed!(integer_sequence_6))
    }
}

impl FastHashTuple<TupleStructTypeCheckForNull> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStructTypeCheckForNull) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_7<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStructTypeCheckForNull, p2: integer_sequence_7<usize>) -> usize {
        fast_hash_combine_with_value_struct_type_atomic_memory_order_optional(
            get_copy_struct_type_0_i32(v),
            get_copy_struct_type_1_i32(v),
            *get_copy_struct_type_2(v),
            *get_copy_struct_type_3(v),
            get_copy_struct_type_4(v),
            *get_copy_struct_type_5(v),
            *get_copy_struct_type_6(v),
        )
    }
}

impl FastHashTuple<TupleStructType> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStructType) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStructType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_struct_type(
            *get_copy_struct_type_0_struct_type(v),
            *get_copy_struct_type_1_struct_type(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashTuple<tuple<T, U, V>> {
    #[inline]
    pub unsafe fn call_tuple_4(self, v: *const tuple<T, U, V>) -> usize
    where
        *const T: FastHashCombineI32<U, V>,
    {
        self.impl_(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline]
    pub unsafe fn call(self, v: *const tuple<T, U, V>) -> usize
    where
        Self: Impl<T, U, V>,
    {
        <Self as Impl<T, U, V>>::impl_(self, v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple<T, U, V>, p2: integer_sequence<usize>) -> usize
    where
        *const T: FastHashCombineI32<U, V>,
    {
        <*const T as FastHashCombineI32<U, V>>::fast_hash_combine(
            get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple_1_3> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_1_3) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline]
    pub unsafe fn call_trap_id(self, v: *const tuple_1_3) -> usize {
        self.impl_trap_id(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_1_3, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_i32(*get_copy_tuple_6(v))
    }

    #[inline(always)]
    pub unsafe fn impl_trap_id(self, v: *const tuple_1_3, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_trap_id(*get_copy_tuple_6(v))
    }
}

impl<const N: usize> FastHashTuple<TupleArray<array<u8, N>>> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleArray<array<u8, N>>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleArray<array<u8, N>>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value::<_, FastHashArray<array<u8, N>>, _, _>(get_copy_array(v))
    }
}

impl FastHashTuple<tuple_1_6> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_1_6) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline]
    pub unsafe fn call_atomic_memory_order(self, v: *const tuple_1_6) -> usize {
        self.impl_atomic_memory_order(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_1_6, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_u8(*get_copy_tuple_8(v))
    }

    #[inline(always)]
    pub unsafe fn impl_atomic_memory_order(self, v: *const tuple_1_6, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_atomic_memory_order(*get_copy_tuple_8(v))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FastHashTuple<tuple_5<T, U, V, W, X>> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_5<T, U, V, W, X>) -> usize
    where
        Self: ImplUsize<T, U, V, W, X>,
    {
        <Self as ImplUsize<T, U, V, W, X>>::impl_(self, v, rt::zeroed!(integer_sequence_5<usize>))
    }
}

impl FastHashTuple<tuple_1_4> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_1_4) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_1_4, p2: integer_sequence_1) -> usize { *get_copy_tuple_5(v) }
}

impl FastHashTuple<TupleSharedFlag> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSharedFlag) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSharedFlag, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_shared_flag_strong_alias_bool(
            get_copy_shared_flag_0(v),
            *get_copy_shared_flag_1(v),
        )
    }
}

impl FastHashTuple<TupleAbortReason> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleAbortReason) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleAbortReason, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_abort_reason(*get_copy_abort_reason(v))
    }
}

impl FastHashTuple<TupleAllocationType> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleAllocationType) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleAllocationType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_allocation_type_allocation_alignment(
            *get_copy_allocation_type_0(v),
            *get_copy_allocation_type_1(v),
        )
    }
}

impl FastHashTuple<TupleConvertReceiverMode> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleConvertReceiverMode) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleConvertReceiverMode, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_convert_receiver_mode(*get_copy_convert_receiver_mode(v))
    }
}

impl FastHashTuple<TupleCreateArgumentsType> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleCreateArgumentsType) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleCreateArgumentsType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_create_arguments_type(
            get_copy_create_arguments_type_0(v),
            *get_copy_create_arguments_type_1(v),
        )
    }
}

impl FastHashTuple<TupleElementsKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleElementsKind) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleElementsKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_elements_kind(*get_copy_elements_kind(v))
    }
}

impl FastHashTuple<tuple_1_5> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_1_5) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_1_5, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_6(*get_copy_tuple_3(v))
    }
}

impl FastHashTuple<TupleObjectConversionLazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleObjectConversionLazyDeoptOnThrow) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleObjectConversionLazyDeoptOnThrow, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_object_conversion(
            *get_copy_object_conversion_0_lazy_deopt_on_throw(v),
            get_copy_object_conversion_1(v),
        )
    }
}

impl FastHashTuple<TupleRootIndex> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleRootIndex) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleRootIndex, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_root_index(*get_copy_root_index(v))
    }
}

impl FastHashTuple<TupleExternalPointerTagRange> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleExternalPointerTagRange) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleExternalPointerTagRange, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_external_pointer_tag_range_tag_range(*get_copy_external_pointer_tag_range(v))
    }
}

impl FastHashTupleMapRef {
    #[inline]
    pub unsafe fn call_check_maps_flags(
        self,
        v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
    ) -> usize {
        self.impl_check_maps_flags(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_check_maps_flags(
        self,
        v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_map_ref(get_copy_0_tuple(v), get_copy_1_tuple(v), get_copy_2_2(v))
    }
}

impl FastHashTuple<TupleCheckForNull> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleCheckForNull) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleCheckForNull, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_check_for_null_shared_flag(
            *get_copy_check_for_null_0(v),
            get_copy_check_for_null_1(v),
        )
    }
}

impl FastHashTuple<TupleGrowFastElementsMode> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleGrowFastElementsMode) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleGrowFastElementsMode, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_grow_fast_elements_mode(
            get_copy_grow_fast_elements_mode_0(v),
            get_copy_grow_fast_elements_mode_1(v),
        )
    }
}

impl FastHashTuple<TupleStackCheckKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStackCheckKind) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStackCheckKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_stack_check_kind(*get_copy_stack_check_kind(v))
    }
}

impl FastHashTuple<TupleArgumentsLengthOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleArgumentsLengthOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleArgumentsLengthOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_arguments_length_op_kind(
            get_copy_arguments_length_op_kind_0(v),
            *get_copy_arguments_length_op_kind_1(v),
        )
    }
}

impl FastHashTupleBinOp {
    #[inline]
    pub unsafe fn call_value_type(
        self,
        v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
    ) -> usize {
        self.impl_value_type(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_value_type(
        self,
        v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_value_bin_op_value_type(
            *get_copy_0_3(v),
            *get_copy_1_3(v),
            get_copy_2_tuple(v),
            *get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<TupleAtomicWord32PairOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleAtomicWord32PairOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleAtomicWord32PairOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_atomic_word32_pair_op_kind(
            get_copy_atomic_word32_pair_op_kind_0(v),
            *get_copy_atomic_word32_pair_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleBigIntBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleBigIntBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBigIntBinopOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_bigint_binop_op_kind(*get_copy_bigint_binop_op_kind(v))
    }
}

impl FastHashTuple<TupleBigIntComparisonOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleBigIntComparisonOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBigIntComparisonOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_bigint_comparison_op_kind(*get_copy_bigint_comparison_op_kind(v))
    }
}

impl FastHashTuple<TupleBigIntUnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleBigIntUnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBigIntUnaryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_bigint_unary_op_kind(*get_copy_bigint_unary_op_kind(v))
    }
}

impl FastHashTuple<tuple<*mut Block, *mut Block, BranchHint>> {
    #[inline]
    pub unsafe fn call_block(self, v: *const tuple<*mut Block, *mut Block, BranchHint>) -> usize {
        self.impl_block(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_block(
        self,
        v: *const tuple<*mut Block, *mut Block, BranchHint>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_block_block_branch_hint(
            get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> FastHashTuple<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_4<T, U, V, W>) -> usize
    where
        T: FastHashCombineChangeOpKind<U, V, W>,
    {
        self.impl_(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple_4<T, U, V, W>, p2: integer_sequence_4<usize>) -> usize
    where
        T: FastHashCombineChangeOpKind<U, V, W>,
    {
        <T as FastHashCombineChangeOpKind<U, V, W>>::fast_hash_combine(
            *get_copy_0_3(v),
            *get_copy_1_3(v),
            *get_copy_2_tuple(v),
            *get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>> {
    #[inline]
    pub unsafe fn call_check_for_minus_zero_mode(
        self,
        v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
    ) -> usize {
        self.impl_check_for_minus_zero_mode(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_check_for_minus_zero_mode(
        self,
        v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_change_or_deopt_op_kind(get_copy_0_tuple(v), get_copy_1_tuple(v), get_copy_2_2(v))
    }
}

impl FastHashTuple<TupleComparisonOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleComparisonOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleComparisonOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_comparison_op_kind(
            *get_copy_comparison_op_kind_0(v),
            *get_copy_comparison_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleUntaggedKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleUntaggedKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleUntaggedKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_untagged_kind_input_assumptions(
            *get_copy_untagged_kind_0(v),
            *get_copy_untagged_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleJSPrimitiveKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleJSPrimitiveKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleJSPrimitiveKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_js_primitive_kind_feedback_source(
            get_copy_js_primitive_kind_0(v),
            get_copy_js_primitive_kind_1(v),
        )
    }
}

impl FastHashTupleJSPrimitiveKindUntaggedKind {
    #[inline]
    pub unsafe fn call_untagged_kind(
        self,
        v: *const tuple_4<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
        >,
    ) -> usize {
        self.impl_untagged_kind(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_untagged_kind(
        self,
        v: *const tuple_4<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
        >,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_value_js_primitive_kind_untagged_kind(
            get_copy_0_3(v),
            get_copy_1_3(v),
            get_copy_2_tuple(v),
            get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<TupleConvertOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleConvertOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleConvertOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_convert_op_kind_convert_op_kind(
            *get_copy_convert_op_kind_0(v),
            *get_copy_convert_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleDoubleArrayMinMaxOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleDoubleArrayMinMaxOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleDoubleArrayMinMaxOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_double_array_min_max_op_kind(*get_copy_double_array_min_max_op_kind(v))
    }
}

impl FastHashTuple<TupleFindOrderedHashEntryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleFindOrderedHashEntryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleFindOrderedHashEntryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_find_ordered_hash_entry_op_kind(*get_copy_find_ordered_hash_entry_op_kind(v))
    }
}

impl FastHashTuple<TupleFloatBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleFloatBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleFloatBinopOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_float_binop_op_kind(
            *get_copy_float_binop_op_kind_0(v),
            *get_copy_float_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleFloatUnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleFloatUnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleFloatUnaryOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_float_unary_op_kind(
            *get_copy_float_unary_op_kind_0(v),
            *get_copy_float_unary_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleFrameConstantOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleFrameConstantOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleFrameConstantOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_frame_constant_op_kind(*get_copy_frame_constant_op_kind(v))
    }
}

impl FastHashTuple<TupleGenericBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleGenericBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleGenericBinopOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_generic_binop_op_kind(
            *get_copy_generic_binop_op_kind_0(v),
            get_copy_generic_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleGenericUnopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleGenericUnopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleGenericUnopOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_generic_unop_op_kind(
            *get_copy_generic_unop_op_kind_0(v),
            get_copy_generic_unop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleJSStackCheckOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleJSStackCheckOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleJSStackCheckOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_js_stack_check_op_kind(*get_copy_js_stack_check_op_kind(v))
    }
}

impl FastHashTuple<TupleLoadOpKindWriteBarrierKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleLoadOpKindWriteBarrierKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_8))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleLoadOpKindWriteBarrierKind, p2: integer_sequence_8) -> usize {
        fast_hash_combine_with_value_load_op_kind_memory_representation(
            get_copy_load_op_kind_0_memory_representation(v),
            get_copy_load_op_kind_1_memory_representation(v),
            get_copy_load_op_kind_2(v),
            get_copy_load_op_kind_3(v),
            *get_copy_load_op_kind_4(v),
            *get_copy_load_op_kind_5(v),
            *get_copy_load_op_kind_6(v),
            *get_copy_load_op_kind_7(v),
        )
    }
}

impl FastHashTuple<TupleLoadOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleLoadOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleLoadOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_load_op_kind_simd128_load_pair_deinterleave_op_kind(
            *get_copy_load_op_kind_0_simd128_load_pair_deinterleave_op_kind(v),
            *get_copy_load_op_kind_1_simd128_load_pair_deinterleave_op_kind(v),
        )
    }
}

impl FastHashTuple<TupleNewArrayOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleNewArrayOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleNewArrayOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_new_array_op_kind(
            *get_copy_new_array_op_kind_0(v),
            *get_copy_new_array_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleNumericKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleNumericKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleNumericKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_numeric_kind(*get_copy_numeric_kind_0(v), *get_copy_numeric_kind_1(v))
    }
}

impl FastHashTuple<TupleObjectIsOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleObjectIsOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleObjectIsOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_object_is_op_kind(
            *get_copy_object_is_op_kind_0(v),
            *get_copy_object_is_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleOverflowCheckedBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleOverflowCheckedBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleOverflowCheckedBinopOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_overflow_checked_binop_op_kind(
            *get_copy_overflow_checked_binop_op_kind_0(v),
            *get_copy_overflow_checked_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleOverflowCheckedUnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleOverflowCheckedUnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleOverflowCheckedUnaryOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_overflow_checked_unary_op_kind(
            *get_copy_overflow_checked_unary_op_kind_0(v),
            *get_copy_overflow_checked_unary_op_kind_1(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>> {
    #[inline]
    pub unsafe fn call_branch_hint(
        self,
        v: *const tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>,
    ) -> usize {
        self.impl_branch_hint(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_branch_hint(
        self,
        v: *const tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_register_representation_branch_hint(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>> {
    #[inline]
    pub unsafe fn call_input_interpretation(
        self,
        v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
    ) -> usize {
        self.impl_input_interpretation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_input_interpretation(
        self,
        v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_register_representation_input_interpretation_feedback_source(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>> {
    #[inline]
    pub unsafe fn call_register_representation(
        self,
        v: *const tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>,
    ) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_register_representation_register_representation(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, Type, bool>> {
    #[inline]
    pub unsafe fn call_type(self, v: *const tuple<RegisterRepresentation, Type, bool>) -> usize {
        self.impl_type(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_type(
        self,
        v: *const tuple<RegisterRepresentation, Type, bool>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_2::<_, _, FastHashType, fast_hash<RegisterRepresentation>>(
            *get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleSameValueOpMode> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSameValueOpMode) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSameValueOpMode, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_same_value_op_mode(*get_copy_same_value_op_mode(v))
    }
}

impl FastHashTuple<TupleShiftOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleShiftOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleShiftOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_shift_op_kind(*get_copy_shift_op_kind_0(v), *get_copy_shift_op_kind_1(v))
    }
}

impl FastHashTuple<TupleSimd128BinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128BinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128BinopOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_binop_op_kind(*get_copy_simd128_binop_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd128ExtractLaneOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128ExtractLaneOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128ExtractLaneOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_simd128_extract_lane_op_kind(
            *get_copy_simd128_extract_lane_op_kind_0(v),
            *get_copy_simd128_extract_lane_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleSimd128ReduceOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128ReduceOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128ReduceOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_reduce_op_kind(*get_copy_simd128_reduce_op_kind(v))
    }
}

impl FastHashTuple<tuple<Simd128ReplaceLaneOpKind, u8, u8>> {
    #[inline]
    pub unsafe fn call_u8(self, v: *const tuple<Simd128ReplaceLaneOpKind, u8, u8>) -> usize {
        self.impl_u8(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_u8(
        self,
        v: *const tuple<Simd128ReplaceLaneOpKind, u8, u8>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_simd128_replace_lane_op_kind_u8(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleSimd128ReplaceLaneOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128ReplaceLaneOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128ReplaceLaneOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_simd128_replace_lane_op_kind_simd128_replace_lane_op_kind(
            *get_copy_simd128_replace_lane_op_kind_0(v),
            *get_copy_simd128_replace_lane_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleSimd128ShiftOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128ShiftOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128ShiftOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_shift_op_kind(*get_copy_simd128_shift_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd128ShuffleOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128ShuffleOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128ShuffleOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_simd128_shuffle_op_kind(
            get_copy_simd128_shuffle_op_kind_0(v),
            get_copy_simd128_shuffle_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleSimd128SplatOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128SplatOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128SplatOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_splat_op_kind(*get_copy_simd128_splat_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd128TernaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128TernaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128TernaryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_ternary_op_kind(*get_copy_simd128_ternary_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd128TestOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128TestOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128TestOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_test_op_kind(*get_copy_simd128_test_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd128UnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd128UnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128UnaryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd128_unary_op_kind(*get_copy_simd128_unary_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256BinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256BinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256BinopOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_binop_op_kind(*get_copy_simd256_binop_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256ShiftOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256ShiftOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256ShiftOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_shift_op_kind(*get_copy_simd256_shift_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256SplatOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256SplatOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256SplatOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_splat_op_kind(*get_copy_simd256_splat_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256TernaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256TernaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256TernaryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_ternary_op_kind(*get_copy_simd256_ternary_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256UnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256UnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256UnaryOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_unary_op_kind(*get_copy_simd256_unary_op_kind(v))
    }
}

impl FastHashTuple<TupleSimd256UnpackOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleSimd256UnpackOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd256UnpackOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_simd256_unpack_op_kind(*get_copy_simd256_unpack_op_kind(v))
    }
}

impl FastHashTuple<TupleStringAtOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStringAtOpKind) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStringAtOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_string_at_op_kind(*get_copy_string_at_op_kind(v))
    }
}

impl FastHashTuple<TupleStringComparisonOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStringComparisonOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStringComparisonOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_string_comparison_op_kind(*get_copy_string_comparison_op_kind(v))
    }
}

impl FastHashTuple<TupleStringToCaseIntlOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleStringToCaseIntlOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStringToCaseIntlOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_string_to_case_intl_op_kind(
            *get_copy_string_to_case_intl_op_kind_0(v),
            get_copy_string_to_case_intl_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleUntaggedKind_2> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleUntaggedKind_2) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleUntaggedKind_2, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_untagged_kind_input_assumptions_2(
            *get_copy_untagged_kind_0_2(v),
            *get_copy_untagged_kind_1_2(v),
        )
    }
}

impl FastHashTuple<tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>> {
    #[inline]
    pub unsafe fn call_float_representation(
        self,
        v: *const tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>,
    ) -> usize {
        self.impl_float_representation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_float_representation(
        self,
        v: *const tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_try_change_op_kind(*get_copy_0_tuple(v), *get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTuple<TupleWord32PairBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleWord32PairBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleWord32PairBinopOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_word32_pair_binop_op_kind(*get_copy_word32_pair_binop_op_kind(v))
    }
}

impl FastHashTuple<TupleWord64AddSub128BinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleWord64AddSub128BinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleWord64AddSub128BinopOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_word64_add_sub128_binop_op_kind(*get_copy_word64_add_sub128_binop_op_kind(v))
    }
}

impl FastHashTuple<TupleWord64MulWideOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleWord64MulWideOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleWord64MulWideOpKind, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_word64_mul_wide_op_kind(*get_copy_word64_mul_wide_op_kind(v))
    }
}

impl FastHashTupleWordBinopDeoptOnOverflowOpKind {
    #[inline]
    pub unsafe fn call_word_representation(
        self,
        v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
    ) -> usize {
        self.impl_word_representation(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_representation(
        self,
        v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_value_word_binop_deopt_on_overflow_op_kind(
            get_copy_0_3(v),
            get_copy_1_3(v),
            get_copy_2_tuple(v),
            *get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<TupleWordBinopOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleWordBinopOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleWordBinopOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_word_binop_op_kind(
            *get_copy_word_binop_op_kind_0(v),
            *get_copy_word_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleWordUnaryOpKind> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleWordUnaryOpKind) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleWordUnaryOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_word_unary_op_kind(
            *get_copy_word_unary_op_kind_0(v),
            *get_copy_word_unary_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleValueTypeTrapId> {
    #[inline]
    pub unsafe fn call(self, v: *const TupleValueTypeTrapId) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleValueTypeTrapId, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_value_type_value_type(*get_copy_value_type_0_trap_id(v), *get_copy_value_type_1(v))
    }
}

impl FastHashTuple<TupleStructTypeBool> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleStructTypeBool, p2: integer_sequence_6) -> usize {
        fast_hash_combine_with_value_struct_type_check_for_null(
            get_copy_0_6(v),
            get_copy_1_6(v),
            *get_copy_2_6(v),
            *get_copy_3_4(v),
            *get_copy_4_2(v),
            get_copy_5(v),
        )
    }
}

impl FastHashTuple<tuple<i32, RegisterRepresentation, *const i8>> {
    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const tuple<i32, RegisterRepresentation, *const i8>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_i32_str(get_copy_0_tuple(v), get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTuple<TupleUsizeNameRef> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleUsizeNameRef, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_value_with_4_args_2::<_, _, _, _, _, _, _, _, fast_hash<usize>>(
            get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_5(v),
            *get_copy_3_tuple(v),
            get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleNameRefWeakHomomorphicFixedArrayRef> {
    #[inline(always)]
    pub unsafe fn impl_(
        self,
        v: *const TupleNameRefWeakHomomorphicFixedArrayRef,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_value_name_ref_weak_homomorphic_fixed_array_ref(
            get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_5(v),
            get_copy_3_tuple(v),
            get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleBinOpStructType> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBinOpStructType, p2: integer_sequence_6) -> usize {
        fast_hash_combine_with_value_bin_op_struct_type(
            get_copy_0_6(v),
            get_copy_1_6(v),
            get_copy_2_6(v),
            *get_copy_3_4(v),
            *get_copy_4_2(v),
            *get_copy_5(v),
        )
    }
}

impl FastHashTuple<TupleBinOpRegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleBinOpRegisterRepresentation, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_value_bin_op_register_representation(
            *get_copy_0_5(v),
            *get_copy_1_5(v),
            *get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTupleBlock {
    #[inline(always)]
    pub unsafe fn impl_block(
        self,
        v: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_block_block_effect_handler(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, CppHeapPointerTagRange, i32>> {
    #[inline(always)]
    pub unsafe fn impl_trusted_pointer_tag_range(
        self,
        v: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_load_op_kind_trusted_pointer_tag_range(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleLoadOpKindRegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleLoadOpKindRegisterRepresentation, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_value_with_4_args::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
            get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>> {
    #[inline(always)]
    pub unsafe fn impl_transform_kind(
        self,
        v: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_load_op_kind_transform_kind(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>> {
    #[inline(always)]
    pub unsafe fn impl_transform_kind(
        self,
        v: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_load_op_kind_transform_kind_2(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleSimd128LaneMemoryOpMode> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: *const TupleSimd128LaneMemoryOpMode, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_value_simd128_lane_memory_op_mode(
            get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_5(v),
            get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleTransitionAndStoreArrayElementOpKind> {
    #[inline(always)]
    pub unsafe fn impl_map(
        self,
        v: *const TupleTransitionAndStoreArrayElementOpKind,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_value_transition_and_store_array_element_op_kind(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder> {
    #[inline(always)]
    pub unsafe fn impl_(
        self,
        v: *const TupleValueTypeSharedFlagAtomicMemoryOrder,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_value_value_type_atomic_memory_order_optional(
            *get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

pub trait ImplStructType<T, U, V, W, X>: Sized {
    unsafe fn impl_(this: Self, v: *const tuple_6<T, U, V, W, CheckForNull, X>, p2: integer_sequence_6) -> usize;
}

pub trait Impl<T, U, V>: Sized {
    unsafe fn impl_(this: Self, v: *const tuple<T, U, V>, p2: integer_sequence<usize>) -> usize;
}

pub trait ImplUsize<T, U, V, W, X>: Sized {
    unsafe fn impl_(this: Self, v: *const tuple_5<T, U, V, W, X>, p2: integer_sequence_5<usize>) -> usize;
}

rt::forward!(FastHashTuple<tuple_0> as Call<tuple_0, (), ()>: call(this: Self, v: tuple_0) -> usize = Self::call);

impl<T: Copy, U: Copy, V: Copy> Call<*const T, U, V> for FastHashTuple<T>
where
    V: Call<U, (), ()>,
    *const T: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn call(this: Self, v: *const T) -> usize { FastHashTuple::<T>::call_tuple_2::<U, V>(this, v) }
}

pub trait FastHashCombineI32<Ts0, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1) -> usize;
}

pub trait FastHashCombineChangeOpKind<Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1, vs_3: Ts2) -> usize;
}

pub trait GetTsCallDescriptor<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait Get<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait GetTsCallDescriptor_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

pub trait Get_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

rt::forward!(FastHashTuple<TupleStructTypeBool> as ImplStructType<*const StructType, ModuleTypeIndex, i32, bool, optional<u8>>: impl_(this: Self, v: *const TupleStructTypeBool, p2: integer_sequence_6) -> usize = Self::impl_);
rt::forward!(FastHashTuple<tuple<i32, RegisterRepresentation, *const i8>> as Impl<i32, RegisterRepresentation, *const i8>: impl_(this: Self, v: *const tuple<i32, RegisterRepresentation, *const i8>, p2: integer_sequence<usize>) -> usize = Self::impl_register_representation);
rt::forward!(FastHashTuple<TupleUsizeNameRef> as ImplUsize<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>: impl_(this: Self, v: *const TupleUsizeNameRef, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
rt::forward!(FastHashTuple<TupleNameRefWeakHomomorphicFixedArrayRef> as ImplUsize<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>: impl_(this: Self, v: *const TupleNameRefWeakHomomorphicFixedArrayRef, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
rt::forward!(FastHashTuple<TupleBinOpStructType> as ImplStructType<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, AtomicMemoryOrder>: impl_(this: Self, v: *const TupleBinOpStructType, p2: integer_sequence_6) -> usize = Self::impl_);
rt::forward!(FastHashTuple<TupleBinOpRegisterRepresentation> as ImplUsize<AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation>: impl_(this: Self, v: *const TupleBinOpRegisterRepresentation, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
rt::forward!(FastHashTupleBlock as Impl<*mut Block, *mut Block, Vector<EffectHandler>>: impl_(this: Self, v: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>, p2: integer_sequence<usize>) -> usize = Self::impl_block);
rt::forward!(FastHashTuple<tuple<LoadOpKind, CppHeapPointerTagRange, i32>> as Impl<LoadOpKind, CppHeapPointerTagRange, i32>: impl_(this: Self, v: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>, p2: integer_sequence<usize>) -> usize = Self::impl_trusted_pointer_tag_range);
rt::forward!(FastHashTuple<TupleLoadOpKindRegisterRepresentation> as ImplUsize<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>: impl_(this: Self, v: *const TupleLoadOpKindRegisterRepresentation, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
rt::forward!(FastHashTuple<tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>> as Impl<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>: impl_(this: Self, v: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>, p2: integer_sequence<usize>) -> usize = Self::impl_transform_kind);
rt::forward!(FastHashTuple<tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>> as Impl<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>: impl_(this: Self, v: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>, p2: integer_sequence<usize>) -> usize = Self::impl_transform_kind);
rt::forward!(FastHashTuple<TupleSimd128LaneMemoryOpMode> as ImplUsize<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>: impl_(this: Self, v: *const TupleSimd128LaneMemoryOpMode, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
rt::forward!(FastHashTuple<TupleTransitionAndStoreArrayElementOpKind> as Impl<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>: impl_(this: Self, v: *const TupleTransitionAndStoreArrayElementOpKind, p2: integer_sequence<usize>) -> usize = Self::impl_map);
rt::forward!(FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder> as ImplUsize<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>: impl_(this: Self, v: *const TupleValueTypeSharedFlagAtomicMemoryOrder, p2: integer_sequence_5<usize>) -> usize = Self::impl_);

pub trait Call<T, U, V>: Sized {
    unsafe fn call(this: Self, v: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bool_atomic_memory_order(
    v: bool,
    vs: *const optional<u8>,
    vs_2: *const SharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_strong_alias::<_, _, FastHashOptional>(vs, vs_2),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_strong_alias<T: Copy, U: Copy, V: Copy>(
    v: T,
    vs: *const StrongAlias<U, bool>,
) -> usize
where
    V: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<StrongAlias<U, bool>>(vs),
        <V as Call<T, (), ()>>::call(rt::zeroed::<V>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    v: *const T,
    vs: U,
) -> usize
where
    V: Call<U, W, X>,
    Y: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, V, W, X>(vs),
        <Y as Call<T, (), ()>>::call(rt::zeroed::<Y>(), *v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bool_trusted_pointer_tag(v: bool, vs: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_trusted_pointer_tag(vs),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bool_check_for_null(
    v: bool,
    vs: CheckForNull,
    vs_2: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_null_atomic_memory_order_optional(vs, vs_2),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_feedback_source<T: Copy>(v: *const T, vs: *const FeedbackSource) -> usize
where
    hash<T>: hashing::Call<T, ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<FeedbackSource>(vs),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bool_trap_id(v: bool, vs: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_trap_id(vs), rt::zeroed!(fast_hash<bool>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value<T: Copy, U: Copy, V: Copy, W: Copy>(v: T) -> usize
where
    U: Call<T, V, W>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), <U as Call<T, V, W>>::call(rt::zeroed::<U>(), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_4<T: Copy, U: Copy>(v: T) -> usize
where
    T: HashValueWithCStr<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_fast_api_call_parameters(
    v: *const FastApiCallParameters,
    vs: RegisterRepresentation,
    vs_2: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_strong_alias::<_, _, fast_hash<RegisterRepresentation>>(vs, vs_2),
        rt::zeroed!(fast_hash<*const FastApiCallParameters>).call_2::<FastApiCallParameters>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_ptr<T: Copy, Ts0: Copy, U: Copy>(v: T, vs: Ts0) -> usize
where
    hash<Ts0>: hashing::Call<Ts0, ()>,
    T: HashValueWithCStr<U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<Ts0>, _, _>(vs),
        rt::zeroed::<fast_hash<T>>().call_2::<U>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_array_type(
    v: *const ArrayType,
    vs: bool,
    vs_2: *const optional<u8>,
    vs_3: *const SharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bool_atomic_memory_order(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<*const ArrayType>).call_2::<ArrayType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type_check_for_null(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_2: i32,
    vs_3: bool,
    vs_4: CheckForNull,
    vs_5: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_module_type_index_check_for_null(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type_atomic_memory_order_optional(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_2: i32,
    vs_3: CheckForNull,
    vs_4: *const optional<u8>,
    vs_5: WriteBarrierKind,
    vs_6: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_module_type_index_atomic_memory_order_optional(vs, vs_2, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type_atomic_memory_order(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_2: i32,
    vs_3: CheckForNull,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_module_type_index_atomic_memory_order(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type(v: *const StructType, vs: ModuleTypeIndex) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_4(vs),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_check_for_null(
    v: i32,
    vs: bool,
    vs_2: CheckForNull,
    vs_3: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bool_check_for_null(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_feedback_source(
    v: *const i32,
    vs: *const bool,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_feedback_source::<bool>(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_i32_bool(v: i32, vs: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<bool>, _, _>(vs),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_bool_i32(v: *const i32, vs: i32, vs_2: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_i32_bool(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_bool_u8(v: i32, vs: u8, vs_2: bool, vs_3: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_u8_bool(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_i32_u8(v: i32, vs: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_u8(vs), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_i32_usize(v: i32, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_atomic_memory_order_optional(
    v: i32,
    vs: CheckForNull,
    vs_2: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_null_struct_set_op_kind(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_atomic_memory_order(
    v: i32,
    vs: CheckForNull,
    vs_2: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_null_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_i32_block(v: *const i32, vs: *mut Block) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_4(vs), rt::zeroed!(fast_hash<i32>).call_i32(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_branch_hint(v: i32, vs: BlockIndex, vs_2: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_index_2(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_str(
    v: *const i32,
    vs: *const RegisterRepresentation,
    vs_2: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_str(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

pub trait FastHashCombineNameRef<T, Ts1, U, T_2, Ts0, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_2: Ts1, vs_3: U) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_u8(v: i32, vs: ModuleTypeIndex, vs_2: u8, vs_3: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_module_type_index_module_type_index(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32(v: i32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_optional_i32(
    v: *const optional<u8>,
    vs: i32,
    vs_2: u8,
    vs_3: bool,
    vs_4: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_bool_u8(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_optional_write_barrier_kind<Ts1: Copy>(
    v: *const optional<u8>,
    vs: WriteBarrierKind,
    vs_2: Ts1,
) -> usize
where
    Ts1: FastHashCombine,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_write_barrier_kind(vs, vs_2),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bool_tuple(v: *const TupleBoolTrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBoolTrapId>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_4<T: Copy>(v: *const tuple_1<*const T>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_1<*const T>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_fast_api_call_parameters_tuple(
    v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>>)
            .call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(v: *const T) -> usize
where
    hash<V>: hashing::Call<V, ()>,
    U: HashValueWithCStr<W>,
    *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_ptr::<U, V, W>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_array_type_tuple(v: *const TupleArrayType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleArrayType>).call_bool(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_6<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const tuple_6<T, U, V, W, CheckForNull, X>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed::<FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>>().call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type_tuple(v: *const TupleStructTypeCheckForNull) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStructTypeCheckForNull>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_type_tuple_2(v: *const TupleStructType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStructType>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_7<T: Copy, U: Copy, V: Copy>(v: *const tuple<T, U, V>) -> usize
where
    *const T: FastHashCombineI32<U, V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, U, V>>>().call_tuple_4(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_3<T: Copy, U: Copy, V: Copy>(v: *const tuple<T, U, V>) -> usize
where
    FastHashTuple<tuple<T, U, V>>: Impl<T, U, V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, U, V>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_i32_tuple(v: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_3>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_array<const N: usize>(v: *const TupleArray<array<u8, N>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<TupleArray<array<u8, N>>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_tuple(v: *const tuple_1_6) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_6>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const tuple_5<T, U, V, W, X>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: ImplUsize<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_5<T, U, V, W, X>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_tuple(v: *const tuple_1_4) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_4>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_8<T: Copy, U: Copy, V: Copy>(v: *const T) -> usize
where
    hash<V>: hashing::Call<V, ()>,
    hash<U>: hashing::Call<U, ()>,
    *const T: Get<U, V> + Get_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_5::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shared_flag_tuple(v: *const TupleSharedFlag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSharedFlag>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_2<T: Copy, U: Copy>(v: *const T) -> usize
where
    hash<U>: hashing::Call<*const U, ()>,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_abort_reason_tuple(v: *const TupleAbortReason) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleAbortReason>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_allocation_type_tuple(v: *const TupleAllocationType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleAllocationType>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_tuple(v: *const tuple_1_6) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_6>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_convert_receiver_mode_tuple(v: *const TupleConvertReceiverMode) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleConvertReceiverMode>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_create_arguments_type_tuple(v: *const TupleCreateArgumentsType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleCreateArgumentsType>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_elements_kind_tuple(v: *const TupleElementsKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleElementsKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_9(v: *const tuple_1_5) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_5>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_object_conversion_tuple(
    v: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleObjectConversionLazyDeoptOnThrow>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_root_index_tuple(v: *const TupleRootIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleRootIndex>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_external_pointer_tag_range_tuple(
    v: *const TupleExternalPointerTagRange,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleExternalPointerTagRange>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_map_ref_tuple(
    v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleMapRef).call_check_maps_flags(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_5<T: Copy, U: Copy, V: Copy>(v: *const T) -> usize
where
    U: HashValueWithCStr<V>,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_3::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_null_tuple(v: *const TupleCheckForNull) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleCheckForNull>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_grow_fast_elements_mode_tuple(v: *const TupleGrowFastElementsMode) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleGrowFastElementsMode>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_stack_check_kind_tuple(v: *const TupleStackCheckKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStackCheckKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_trap_id_tuple(v: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_3>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_arguments_length_op_kind_tuple(
    v: *const TupleArgumentsLengthOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleArgumentsLengthOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bin_op_tuple(
    v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleBinOp).call_value_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_word32_pair_op_kind_tuple(
    v: *const TupleAtomicWord32PairOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleAtomicWord32PairOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_binop_op_kind_tuple(v: *const TupleBigIntBinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBigIntBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_comparison_op_kind_tuple(
    v: *const TupleBigIntComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBigIntComparisonOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_unary_op_kind_tuple(v: *const TupleBigIntUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBigIntUnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_tuple(v: *const tuple<*mut Block, *mut Block, BranchHint>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<*mut Block, *mut Block, BranchHint>>).call_block(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_10<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_4<T, U, V, W>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_change_or_deopt_op_kind_tuple(
    v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>>)
            .call_check_for_minus_zero_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_comparison_op_kind_tuple(v: *const TupleComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleComparisonOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_untagged_kind_tuple(v: *const TupleUntaggedKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleUntaggedKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_primitive_kind_tuple(v: *const TupleJSPrimitiveKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleJSPrimitiveKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_primitive_kind_tuple_2(
    v: *const tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTupleJSPrimitiveKindUntaggedKind).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_convert_op_kind_tuple(v: *const TupleConvertOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleConvertOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_double_array_min_max_op_kind_tuple(
    v: *const TupleDoubleArrayMinMaxOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleDoubleArrayMinMaxOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_find_ordered_hash_entry_op_kind_tuple(
    v: *const TupleFindOrderedHashEntryOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleFindOrderedHashEntryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_float_binop_op_kind_tuple(v: *const TupleFloatBinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleFloatBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_float_unary_op_kind_tuple(v: *const TupleFloatUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleFloatUnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_frame_constant_op_kind_tuple(v: *const TupleFrameConstantOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleFrameConstantOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_generic_binop_op_kind_tuple(v: *const TupleGenericBinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleGenericBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_generic_unop_op_kind_tuple(v: *const TupleGenericUnopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleGenericUnopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_stack_check_op_kind_tuple(v: *const TupleJSStackCheckOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleJSStackCheckOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_tuple(v: *const TupleLoadOpKindWriteBarrierKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleLoadOpKindWriteBarrierKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_tuple_2(v: *const TupleLoadOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleLoadOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_new_array_op_kind_tuple(v: *const TupleNewArrayOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleNewArrayOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_numeric_kind_tuple(v: *const TupleNumericKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleNumericKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_object_is_op_kind_tuple(v: *const TupleObjectIsOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleObjectIsOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_overflow_checked_binop_op_kind_tuple(
    v: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleOverflowCheckedBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_overflow_checked_unary_op_kind_tuple(
    v: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleOverflowCheckedUnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_tuple(
    v: *const tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>>)
            .call_branch_hint(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_tuple_2(
    v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(
            FastHashTuple<tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>>
        )
        .call_input_interpretation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_tuple_3(
    v: *const tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>>)
            .call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_tuple_4(
    v: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<RegisterRepresentation, Type, bool>>).call_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_same_value_op_mode_tuple(v: *const TupleSameValueOpMode) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSameValueOpMode>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shift_op_kind_tuple(v: *const TupleShiftOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleShiftOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_binop_op_kind_tuple(v: *const TupleSimd128BinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128BinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_extract_lane_op_kind_tuple(
    v: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128ExtractLaneOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_reduce_op_kind_tuple(v: *const TupleSimd128ReduceOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128ReduceOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_replace_lane_op_kind_tuple(
    v: *const tuple<Simd128ReplaceLaneOpKind, u8, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<Simd128ReplaceLaneOpKind, u8, u8>>).call_u8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_replace_lane_op_kind_tuple_2(
    v: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128ReplaceLaneOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_shift_op_kind_tuple(v: *const TupleSimd128ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128ShiftOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_shuffle_op_kind_tuple(v: *const TupleSimd128ShuffleOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128ShuffleOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_splat_op_kind_tuple(v: *const TupleSimd128SplatOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128SplatOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_ternary_op_kind_tuple(v: *const TupleSimd128TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128TernaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_test_op_kind_tuple(v: *const TupleSimd128TestOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128TestOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_unary_op_kind_tuple(v: *const TupleSimd128UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd128UnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_binop_op_kind_tuple(v: *const TupleSimd256BinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256BinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_shift_op_kind_tuple(v: *const TupleSimd256ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256ShiftOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_splat_op_kind_tuple(v: *const TupleSimd256SplatOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256SplatOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_ternary_op_kind_tuple(v: *const TupleSimd256TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256TernaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_unary_op_kind_tuple(v: *const TupleSimd256UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256UnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_unpack_op_kind_tuple(v: *const TupleSimd256UnpackOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSimd256UnpackOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_at_op_kind_tuple(v: *const TupleStringAtOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStringAtOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_comparison_op_kind_tuple(
    v: *const TupleStringComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStringComparisonOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_to_case_intl_op_kind_tuple(
    v: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStringToCaseIntlOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_untagged_kind_tuple_2(v: *const TupleUntaggedKind_2) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleUntaggedKind_2>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_try_change_op_kind_tuple(
    v: *const tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>>)
            .call_float_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word32_pair_binop_op_kind_tuple(
    v: *const TupleWord32PairBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleWord32PairBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word64_add_sub128_binop_op_kind_tuple(
    v: *const TupleWord64AddSub128BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleWord64AddSub128BinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word64_mul_wide_op_kind_tuple(v: *const TupleWord64MulWideOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleWord64MulWideOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_binop_deopt_on_overflow_op_kind_tuple(
    v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTupleWordBinopDeoptOnOverflowOpKind).call_word_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_binop_op_kind_tuple(v: *const TupleWordBinopOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleWordBinopOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_unary_op_kind_tuple(v: *const TupleWordUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleWordUnaryOpKind>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_value_type_tuple(v: *const TupleValueTypeTrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleValueTypeTrapId>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_u8_bool(v: u8, vs: bool, vs_2: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bool_trusted_pointer_tag(vs, vs_2),
        rt::zeroed!(fast_hash<u8>).call_u8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_bool(v: u8, vs: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<bool>, _, _>(vs),
        rt::zeroed!(fast_hash<u8>).call_u8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_i32(v: *const u8, vs: i32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_i32(vs), rt::zeroed!(fast_hash<u8>).call_u8(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_u8_u8(v: u8, vs: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_u8(vs), rt::zeroed!(fast_hash<u8>).call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8(v: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u8>).call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_i32(
    v: *const usize,
    vs: i32,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_branch_hint(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_u8(v: usize, vs: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_u8(vs), rt::zeroed!(fast_hash<usize>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_usize_call_descriptor_flag(
    v: *const usize,
    vs: *const usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: usize,
    vs_6: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_usize_usize_usize(vs, vs_2, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_usize_usize(
    v: *const usize,
    vs: *const usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: usize,
    vs_5: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_4_args::<usize, usize, usize, usize, Flags<CallDescriptorFlag, u32>>(
            vs, vs_2, vs_3, vs_4, vs_5,
        ),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_4_args<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    v: *const T,
    vs: *const Ts0,
    vs_2: *const Ts1,
    vs_3: Ts2,
    vs_4: Ts3,
) -> usize
where
    *const Ts1: FastHashCombineUsize<Ts2, Ts3>,
    hash<Ts0>: hashing::Call<Ts0, ()>,
    hash<T>: hashing::Call<T, ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args::<Ts0, Ts1, Ts2, Ts3>(vs, vs_2, vs_3, vs_4),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_3_args<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy>(
    v: *const T,
    vs: *const Ts0,
    vs_2: Ts1,
    vs_3: Ts2,
) -> usize
where
    *const Ts0: FastHashCombineUsize<Ts1, Ts2>,
    hash<T>: hashing::Call<T, ()>,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombineUsize<Ts1, Ts2>>::fast_hash_combine(vs, vs_2, vs_3),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

pub trait FastHashCombineUsize<Ts0, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_usize(
    v: *const usize,
    vs: usize,
    vs_2: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<_, _, fast_hash<Flags<CallDescriptorFlag, u32>>, fast_hash<usize>, _, _>(
            vs, vs_2,
        ),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    v: T,
    vs: U,
) -> usize
where
    V: Call<U, X, Y>,
    W: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, V, X, Y>(vs),
        <W as Call<T, (), ()>>::call(rt::zeroed::<W>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_4_args_2<
    T: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    v: *const T,
    vs: U,
    vs_2: V,
    vs_3: Ts2,
    vs_4: W,
) -> usize
where
    U: FastHashCombineNameRef<V, Ts2, W, Ts0, Ts1, Ts3>,
    X: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombineNameRef<V, Ts2, W, Ts0, Ts1, Ts3>>::fast_hash_combine(vs, vs_2, vs_3, vs_4),
        <X as Call<T, (), ()>>::call(rt::zeroed::<X>(), *v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_effect_handler(v: usize, vs: *const EffectHandler) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_5::<_, FastHashEffectHandler>(vs),
        rt::zeroed!(fast_hash<usize>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize_switch_op_case(v: *const usize, vs: SwitchOpCase) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_5::<_, FastHashSwitchOpCase>(vs),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shared_flag_strong_alias_bool(v: *const SharedFlag, vs: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<bool>, _, _>(vs),
        rt::zeroed!(fast_hash<SharedFlag>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shared_flag_strong_alias_atomic_memory_order_optional(
    v: *const SharedFlag,
    vs: *const optional<u8>,
    vs_2: WriteBarrierKind,
    vs_3: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_optional_write_barrier_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<SharedFlag>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shared_flag_strong_alias_atomic_memory_order(
    v: *const SharedFlag,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<SharedFlag>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_3<T: Copy>(v: *const T) -> usize
where
    hash<T>: hashing::Call<*const T, ()>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args<T: Copy, Ts0: Copy, Ts1: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const T,
    vs: *const Ts0,
    vs_2: Ts1,
) -> usize
where
    U: Call<Ts1, (), ()>,
    V: Call<Ts0, (), ()>,
    W: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_2::<_, _, U, (), (), V>(vs, vs_2),
        <W as Call<T, (), ()>>::call(rt::zeroed::<W>(), *v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_bool(v: ConstVector<OpIndex>, vs: *const TupleBoolTrapId) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bool_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_2<T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_1<*const T>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_4(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_fast_api_call_parameters(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_fast_api_call_parameters_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_ptr<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    hash<U>: hashing::Call<U, ()>,
    T: HashValueWithCStr<V>,
    *const Ts0: GetTsCallDescriptor<T, U> + GetTsCallDescriptor_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_ptr::<Ts0, T, U, V>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_array_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArrayType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_array_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_6<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_6<T, U, V, W, CheckForNull, X>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_6(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_struct_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleStructTypeCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_struct_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_struct_type_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleStructType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_struct_type_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_7<T: Copy, U: Copy, V: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<T, U, V>,
) -> usize
where
    *const T: FastHashCombineI32<U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_7(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple<T: Copy, U: Copy, V: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<T, U, V>,
) -> usize
where
    FastHashTuple<tuple<T, U, V>>: Impl<T, U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_i32(v: *const ConstVector<OpIndex>, vs: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_u8_array<const N: usize>(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArray<array<u8, N>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_array(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_u8_tuple(v: ConstVector<OpIndex>, vs: *const tuple_1_6) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_5<T, U, V, W, X>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: ImplUsize<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_usize(v: ConstVector<OpIndex>, vs: *const tuple_1_4) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_usize_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_8<Ts0: Copy, T: Copy, U: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    hash<U>: hashing::Call<U, ()>,
    hash<T>: hashing::Call<T, ()>,
    *const Ts0: Get<T, U> + Get_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_8::<Ts0, T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_shared_flag(
    v: ConstVector<OpIndex>,
    vs: *const TupleSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_shared_flag_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_lazy_deopt_on_throw(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_2::<TupleLazyDeoptOnThrow, LazyDeoptOnThrow>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_abort_reason(
    v: ConstVector<OpIndex>,
    vs: *const TupleAbortReason,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_abort_reason_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_allocation_type(
    v: ConstVector<OpIndex>,
    vs: *const TupleAllocationType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_allocation_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_atomic_memory_order(
    v: ConstVector<OpIndex>,
    vs: *const tuple_1_6,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_convert_receiver_mode(
    v: ConstVector<OpIndex>,
    vs: *const TupleConvertReceiverMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_convert_receiver_mode_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_create_arguments_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleCreateArgumentsType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_create_arguments_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_elements_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleElementsKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_elements_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_9(v: ConstVector<OpIndex>, vs: *const tuple_1_5) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_9(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_object_conversion(
    v: ConstVector<OpIndex>,
    vs: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_object_conversion_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_root_index(
    v: ConstVector<OpIndex>,
    vs: *const TupleRootIndex,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_root_index_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_external_pointer_tag_range(
    v: ConstVector<OpIndex>,
    vs: *const TupleExternalPointerTagRange,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_external_pointer_tag_range_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_map_ref(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_map_ref_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_5<Ts0: Copy, T: Copy, U: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    T: HashValueWithCStr<U>,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_5::<_, T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_check_for_null(
    v: ConstVector<OpIndex>,
    vs: *const TupleCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_null_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_4<Ts0: Copy, T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    hash<T>: hashing::Call<*const T, ()>,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_2::<Ts0, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_grow_fast_elements_mode(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleGrowFastElementsMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_grow_fast_elements_mode_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_stack_check_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleStackCheckKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_stack_check_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_trap_id(v: ConstVector<OpIndex>, vs: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_trap_id_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_arguments_length_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArgumentsLengthOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_arguments_length_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_10<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const tuple_5<T, U, V, W, X>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: ImplUsize<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_bin_op(
    v: ConstVector<OpIndex>,
    vs: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bin_op_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_atomic_word32_pair_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleAtomicWord32PairOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_word32_pair_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_bigint_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleBigIntBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bigint_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_bigint_comparison_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleBigIntComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bigint_comparison_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_bigint_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleBigIntUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_bigint_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_block(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*mut Block, *mut Block, BranchHint>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_11<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_10(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_change_or_deopt_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_change_or_deopt_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_comparison_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_comparison_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_untagged_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_untagged_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_js_primitive_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleJSPrimitiveKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_js_primitive_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_js_primitive_kind_2(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_js_primitive_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_convert_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleConvertOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_convert_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_double_array_min_max_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleDoubleArrayMinMaxOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_double_array_min_max_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_find_ordered_hash_entry_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFindOrderedHashEntryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_find_ordered_hash_entry_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_float_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFloatBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_float_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_float_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFloatUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_float_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_frame_constant_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFrameConstantOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_frame_constant_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_generic_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_generic_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_generic_unop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_generic_unop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_js_stack_check_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleJSStackCheckOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_js_stack_check_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_load_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleLoadOpKindWriteBarrierKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_load_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_load_op_kind_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleLoadOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_load_op_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_new_array_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleNewArrayOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_new_array_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_numeric_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleNumericKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_numeric_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_object_is_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleObjectIsOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_object_is_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_overflow_checked_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_overflow_checked_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_overflow_checked_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_overflow_checked_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_register_representation(
    v: ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_register_representation_2(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_register_representation_3(
    v: ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_register_representation_4(
    v: ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_tuple_4(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_same_value_op_mode(
    v: ConstVector<OpIndex>,
    vs: *const TupleSameValueOpMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_same_value_op_mode_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_shift_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_shift_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_extract_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_extract_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_reduce_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ReduceOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_reduce_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_replace_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple<Simd128ReplaceLaneOpKind, u8, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_replace_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_replace_lane_op_kind_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_replace_lane_op_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_shift_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_shift_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_shuffle_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleSimd128ShuffleOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_shuffle_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_splat_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128SplatOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_splat_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_ternary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128TernaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_ternary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_test_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128TestOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_test_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd128_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128UnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_shift_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256ShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_shift_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_splat_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256SplatOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_splat_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_ternary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256TernaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_ternary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256UnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_simd256_unpack_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd256UnpackOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd256_unpack_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_string_at_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleStringAtOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_string_at_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_string_comparison_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleStringComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_string_comparison_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_string_to_case_intl_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_string_to_case_intl_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_untagged_kind_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleUntaggedKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_untagged_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_try_change_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_try_change_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word32_pair_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWord32PairBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word32_pair_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word64_add_sub128_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWord64AddSub128BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word64_add_sub128_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word64_mul_wide_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWord64MulWideOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word64_mul_wide_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word_binop_deopt_on_overflow_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word_binop_deopt_on_overflow_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWordBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_word_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWordUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_value_type(
    v: ConstVector<OpIndex>,
    vs: *const TupleValueTypeTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_value_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_usize<T: Copy, U: Copy>(v: T, vs: usize) -> usize
where
    U: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(vs, <U as Call<T, (), ()>>::call(rt::zeroed::<U>(), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_2<T: Copy, U: Copy, V: Copy, W: Copy>(v: T, vs: U, vs_2: bool) -> usize
where
    V: Call<U, (), ()>,
    W: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<U, bool, fast_hash<bool>, V, (), ()>(vs, vs_2),
        <W as Call<T, (), ()>>::call(rt::zeroed::<W>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_index<T: Copy, U: Copy>(
    v: T,
    vs: BlockIndex,
    vs_2: BranchHint,
) -> usize
where
    U: Call<T, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_index_2(vs, vs_2),
        <U as Call<T, (), ()>>::call(rt::zeroed::<U>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_effect_handler(
    v: *const ConstVector<OpIndex>,
    vs: *const BlockIndex,
    vs_2: *const BlockIndex,
    vs_3: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args::<
            _,
            _,
            _,
            FastHashVector<Vector<EffectHandler>>,
            FastHashBlockIndex,
            FastHashBlockIndex,
        >(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_branch_hint(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_index::<_, FastHashBlockIndex>(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_op_index(
    v: *const ConstVector<OpIndex>,
    vs: *const TSCallDescriptor,
    vs_2: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_ts_call_descriptor(vs, vs_2),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_switch_op_case(
    v: *const Vector<SwitchOpCase>,
    vs: *mut Block,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_branch_hint(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<SwitchOpCase>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_abort_reason(v: AbortReason) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<AbortReason>).call_abort_reason(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_allocation_alignment(v: AllocationAlignment) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<AllocationAlignment>).call_allocation_alignment(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_allocation_type_allocation_alignment(
    v: AllocationType,
    vs: AllocationAlignment,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_allocation_alignment(vs),
        rt::zeroed!(fast_hash<AllocationType>).call_allocation_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_allocation_type_allocation_type(v: AllocationType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<AllocationType>).call_allocation_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order(v: AtomicMemoryOrder) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_branch_hint_select_op_implementation(
    v: BranchHint,
    vs: SelectOpImplementation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_select_op_implementation(vs),
        rt::zeroed!(fast_hash<BranchHint>).call_branch_hint(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_branch_hint_branch_hint(v: BranchHint) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<BranchHint>).call_branch_hint(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_code_entrypoint_tag(
    v: *const CodeEntrypointTag,
    vs: *const usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: usize,
    vs_7: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_usize_usize_call_descriptor_flag(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<usize>).call_code_entrypoint_tag(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_convert_receiver_mode(v: ConvertReceiverMode) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ConvertReceiverMode>).call_convert_receiver_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_create_arguments_type(v: *const CreateArgumentsType, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<CreateArgumentsType>).call_create_arguments_type(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_elements_kind(v: ElementsKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ElementsKind>).call_elements_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_6(v: u32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u32>).call_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_object_conversion(
    v: ObjectConversion,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<LazyDeoptOnThrow>(vs),
        rt::zeroed!(fast_hash<ObjectConversion>).call_object_conversion(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_root_index(v: RootIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<RootIndex>).call_root_index(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_external_pointer_tag_range_tag_range(v: CppHeapPointerTagRange) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<CppHeapPointerTagRange>).call_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_trusted_pointer_tag_range(
    v: *const CppHeapPointerTagRange,
    vs: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<CppHeapPointerTagRange>).call_5(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_trusted_pointer_tag(v: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u16>).call_trusted_pointer_tag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_map_ref(
    v: *const ZoneCompactSet<MapRef>,
    vs: *const CheckMapsFlags,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_feedback_source::<CheckMapsFlags>(vs, vs_2),
        rt::zeroed!(fast_hash<ZoneCompactSet<MapRef>>).call_2::<MapRef>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_call_descriptor_kind(
    v: *const CallDescriptorKind,
    vs: *const CodeEntrypointTag,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: *const usize,
    vs_7: usize,
    vs_8: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_code_entrypoint_tag(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(fast_hash<CallDescriptorKind>).call_call_descriptor_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_minus_zero_mode_feedback_source(
    v: *const CheckForMinusZeroMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<CheckForMinusZeroMode>).call_check_for_minus_zero_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_minus_zero_mode_check_for_minus_zero_mode(
    v: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<CheckForMinusZeroMode>).call_check_for_minus_zero_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_null_struct_set_op_kind(
    v: CheckForNull,
    vs: *const optional<u8>,
    vs_2: WriteBarrierKind,
    vs_3: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_optional_write_barrier_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_null_atomic_memory_order_optional(
    v: CheckForNull,
    vs: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, FastHashOptional, _, _>(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_null_shared_flag(v: CheckForNull, vs: *const SharedFlag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<SharedFlag>(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_check_for_null_atomic_memory_order(
    v: CheckForNull,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_feedback_source_bool(
    v: *const FeedbackSource,
    vs: bool,
    vs_2: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_strong_alias::<_, _, fast_hash<bool>>(vs, vs_2),
        rt::zeroed!(fast_hash<FeedbackSource>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_feedback_source_check_for_minus_zero_mode(
    v: *const FeedbackSource,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_minus_zero_mode_check_for_minus_zero_mode(vs),
        rt::zeroed!(fast_hash<FeedbackSource>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_grow_fast_elements_mode(
    v: *const GrowFastElementsMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<GrowFastElementsMode>).call_grow_fast_elements_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_memory_access_kind(
    v: MemoryAccessKind,
    vs: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<RegisterRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<MemoryAccessKind>).call_memory_access_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_name_ref_feedback_source(
    v: *const NameRef,
    vs: *const FeedbackSource,
    vs_2: bool,
    vs_3: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_feedback_source_bool(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<NameRef>).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_name_ref_weak_homomorphic_fixed_array_ref(
    v: *const NameRef,
    vs: *const WeakHomomorphicFixedArrayRef,
    vs_2: *const i32,
    vs_3: *const bool,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_weak_homomorphic_fixed_array_ref(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<NameRef>).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_stack_check_kind(v: StackCheckKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StackCheckKind>).call_stack_check_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_trap_id(v: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_weak_homomorphic_fixed_array_ref(
    v: *const WeakHomomorphicFixedArrayRef,
    vs: *const i32,
    vs_2: *const bool,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_feedback_source(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<WeakHomomorphicFixedArrayRef>).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_write_barrier_kind(
    v: *const WriteBarrierKind,
    vs: *const optional<u8>,
    vs_2: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_optional_i32(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_write_barrier_kind<Ts0: Copy>(v: WriteBarrierKind, vs: Ts0) -> usize
where
    Ts0: FastHashCombine,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine>::fast_hash_combine(vs),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_arguments_length_op_kind(v: *const ArgumentsLengthOpKind, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<ArgumentsLengthOpKind>).call_arguments_length_op_kind(*v),
    )
}

pub trait FastHashCombine: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_array_set_op_kind(v: ArraySetOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ArraySetOpKind>).call_array_set_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bin_op_struct_type(
    v: *const AtomicRMWOpBinOp,
    vs: *const *const StructType,
    vs_2: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_struct_type_atomic_memory_order(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bin_op_register_representation(
    v: AtomicRMWOpBinOp,
    vs: RegisterRepresentation,
    vs_2: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_memory_representation(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bin_op_value_type(
    v: AtomicRMWOpBinOp,
    vs: ValueType,
    vs_2: *const SharedFlag,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_value_type_atomic_memory_order(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_word32_pair_op_kind(
    v: *const AtomicWord32PairOpKind,
    vs: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<AtomicWord32PairOpKind>).call_atomic_word32_pair_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_binop_op_kind(v: BigIntBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntBinopOpKind>).call_bigint_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_comparison_op_kind(v: BigIntComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntComparisonOpKind>).call_bigint_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_bigint_unary_op_kind(v: BigIntUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntUnaryOpKind>).call_bigint_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_effect_handler(
    v: *const *mut Block,
    vs: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, FastHashVector<Vector<EffectHandler>>, _, _>(vs),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_branch_hint(v: *mut Block, vs: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_branch_hint_branch_hint(vs),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_block_effect_handler(
    v: *const *mut Block,
    vs: *const *mut Block,
    vs_2: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_effect_handler(vs, vs_2),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_block_branch_hint(
    v: *const *mut Block,
    vs: *mut Block,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_branch_hint(vs, vs_2),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_index_2(v: BlockIndex, vs: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_branch_hint_branch_hint(vs),
        rt::zeroed!(FastHashBlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_change_op_assumption(
    v: ChangeOpAssumption,
    vs: RegisterRepresentation,
    vs_2: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<
            _,
            _,
            fast_hash<RegisterRepresentation>,
            fast_hash<RegisterRepresentation>,
            _,
            _,
        >(vs, vs_2),
        rt::zeroed!(fast_hash<ChangeOpAssumption>).call_change_op_assumption(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_change_op_kind(
    v: ChangeOpKind,
    vs: ChangeOpAssumption,
    vs_2: RegisterRepresentation,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_change_op_assumption(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ChangeOpKind>).call_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_change_or_deopt_op_kind(
    v: *const ChangeOrDeoptOpKind,
    vs: *const CheckForMinusZeroMode,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_minus_zero_mode_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<ChangeOrDeoptOpKind>).call_change_or_deopt_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_comparison_op_kind(
    v: ComparisonOpKind,
    vs: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<RegisterRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<ComparisonOpKind>).call_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_input_assumptions(
    v: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_untagged_kind_input_assumptions(
    v: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    vs: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_input_assumptions(vs),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOpUntaggedKind>).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_primitive_kind_feedback_source(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_primitive_kind_untagged_kind(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    vs: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs_2: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_untagged_kind_check_for_minus_zero_mode(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_untagged_kind_check_for_minus_zero_mode(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs: *const CheckForMinusZeroMode,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_minus_zero_mode_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind>).call_untagged_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_convert_op_kind_convert_op_kind(
    v: ConvertOpKind,
    vs: ConvertOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_convert_op_kind(vs),
        rt::zeroed!(fast_hash<ConvertOpKind>).call_convert_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_convert_op_kind(v: ConvertOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ConvertOpKind>).call_convert_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_input_interpretation_check_for_minus_zero_mode(
    v: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_check_for_minus_zero_mode_check_for_minus_zero_mode(vs),
        rt::zeroed!(fast_hash<ConvertUntaggedToJSPrimitiveOpInputInterpretation>).call_input_interpretation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_primitive_kind_register_representation(
    v: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    vs: RegisterRepresentation,
    vs_2: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_input_interpretation_check_for_minus_zero_mode(
            vs, vs_2, vs_3,
        ),
        rt::zeroed!(fast_hash<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>).call_js_primitive_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_input_interpretation_feedback_source(
    v: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<ConvertWordToSmiOrDeoptOpInputInterpretation>).call_input_interpretation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_double_array_min_max_op_kind(v: DoubleArrayMinMaxOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<DoubleArrayMinMaxOpKind>).call_double_array_min_max_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_5<T: Copy, U: Copy>(v: T) -> usize
where
    U: CallSwitchOpCase<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), <U as CallSwitchOpCase<T>>::call(&mut rt::zeroed::<U>(), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_find_ordered_hash_entry_op_kind(v: FindOrderedHashEntryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<FindOrderedHashEntryOpKind>).call_find_ordered_hash_entry_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_float_binop_op_kind(v: FloatBinopOpKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<FloatRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<FloatBinopOpKind>).call_float_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_float_unary_op_kind(v: FloatUnaryOpKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<FloatRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<FloatUnaryOpKind>).call_float_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_frame_constant_op_kind(v: FrameConstantOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<FrameConstantOpKind>).call_frame_constant_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_generic_binop_op_kind(
    v: GenericBinopOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<LazyDeoptOnThrow>(vs),
        rt::zeroed!(fast_hash<GenericBinopOpKind>).call_generic_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_generic_unop_op_kind(
    v: GenericUnopOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<LazyDeoptOnThrow>(vs),
        rt::zeroed!(fast_hash<GenericUnopOpKind>).call_generic_unop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_js_stack_check_op_kind(v: JSStackCheckOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<JSStackCheckOpKind>).call_js_stack_check_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_trusted_pointer_tag_range(
    v: *const LoadOpKind,
    vs: *const CppHeapPointerTagRange,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_trusted_pointer_tag_range(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_memory_representation(
    v: *const LoadOpKind,
    vs: *const MemoryRepresentation,
    vs_2: *const WriteBarrierKind,
    vs_3: *const optional<u8>,
    vs_4: i32,
    vs_5: u8,
    vs_6: bool,
    vs_7: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_memory_representation_write_barrier_kind(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_lane_kind(
    v: *const LoadOpKind,
    vs: *const LaneKind,
    vs_2: *const u8,
    vs_3: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_lane_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_simd128_load_pair_deinterleave_op_kind(
    v: LoadOpKind,
    vs: Simd128LoadPairDeinterleaveOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_simd128_load_pair_deinterleave_op_kind(vs),
        rt::zeroed!(fast_hash<LoadOpKind>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_transform_kind(
    v: *const LoadOpKind,
    vs: *const Simd128LoadTransformOpTransformKind,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_transform_kind(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_load_op_kind_transform_kind_2(
    v: *const LoadOpKind,
    vs: *const Simd256LoadTransformOpTransformKind,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_transform_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_memory_representation_memory_access_kind(
    v: MemoryRepresentation,
    vs: MemoryAccessKind,
    vs_2: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_memory_access_kind(vs, vs_2),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_memory_representation_write_barrier_kind(
    v: *const MemoryRepresentation,
    vs: *const WriteBarrierKind,
    vs_2: *const optional<u8>,
    vs_3: i32,
    vs_4: u8,
    vs_5: bool,
    vs_6: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_write_barrier_kind(vs, vs_2, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_new_array_op_kind(v: NewArrayOpKind, vs: AllocationType) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_allocation_type_allocation_type(vs),
        rt::zeroed!(fast_hash<NewArrayOpKind>).call_new_array_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_numeric_kind(v: NumericKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<FloatRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<NumericKind>).call_numeric_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_input_assumptions_2(v: ObjectIsOpInputAssumptions) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ObjectIsOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_object_is_op_kind(
    v: ObjectIsOpKind,
    vs: ObjectIsOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_input_assumptions_2(vs),
        rt::zeroed!(fast_hash<ObjectIsOpKind>).call_object_is_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bool(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const bool,
    vs_3: BytecodeOffset,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args::<
            _,
            _,
            _,
            fast_hash<BytecodeOffset>,
            fast_hash<bool>,
            FastHashVector<ConstVector<OpIndex>>,
        >(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args_opcode<Ts0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const Opcode,
    vs: Ts0,
    vs_2: T,
) -> usize
where
    U: Call<T, W, X>,
    V: Call<Ts0, (), ()>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<_, _, U, V, W, X>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bool_tuple(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBoolTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_bool(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_2<T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_1<*const T>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_fast_api_call_parameters(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_fast_api_call_parameters(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_ptr<Ts1: Copy, T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    hash<U>: hashing::Call<U, ()>,
    T: HashValueWithCStr<V>,
    *const Ts1: GetTsCallDescriptor<T, U> + GetTsCallDescriptor_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_ptr::<Ts1, T, U, V>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_array_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleArrayType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_array_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_9<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_6<T, U, V, W, CheckForNull, X>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_6(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_struct_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleStructTypeCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_struct_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_struct_type_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleStructType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_struct_type_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_7<T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<T, U, V>,
) -> usize
where
    *const T: FastHashCombineI32<U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_7(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple<T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<T, U, V>,
) -> usize
where
    FastHashTuple<tuple<T, U, V>>: Impl<T, U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_i32(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_1_3,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_i32(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_u8_array<const N: usize>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleArray<array<u8, N>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_u8_array(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_u8_tuple(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_6,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_u8_tuple(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: T,
) -> usize
where
    U: Call<T, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_2::<ConstVector<OpIndex>, T, U, V, W, FastHashVector<ConstVector<OpIndex>>>(
            vs, vs_2,
        ),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_5<T, U, V, W, X>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: ImplUsize<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_3(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_usize_tuple(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_4,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_usize(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_10<Ts1: Copy, T: Copy, U: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    hash<U>: hashing::Call<U, ()>,
    hash<T>: hashing::Call<T, ()>,
    *const Ts1: Get<T, U> + Get_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_8::<Ts1, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_shared_flag(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_shared_flag(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_lazy_deopt_on_throw(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_lazy_deopt_on_throw(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_abort_reason(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleAbortReason,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_abort_reason(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_allocation_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleAllocationType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_allocation_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_atomic_memory_order(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_6,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_convert_receiver_mode(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleConvertReceiverMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_convert_receiver_mode(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_create_arguments_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleCreateArgumentsType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_create_arguments_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_elements_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleElementsKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_elements_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_6(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_5,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_9(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_object_conversion(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_object_conversion(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_root_index(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleRootIndex,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_root_index(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_external_pointer_tag_range(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleExternalPointerTagRange,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_external_pointer_tag_range(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_map_ref(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_map_ref(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_5<Ts1: Copy, T: Copy, U: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    T: HashValueWithCStr<U>,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_5::<_, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_check_for_null(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_check_for_null(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_4<Ts1: Copy, T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    hash<T>: hashing::Call<*const T, ()>,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_4::<Ts1, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_grow_fast_elements_mode(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleGrowFastElementsMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_grow_fast_elements_mode(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_stack_check_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleStackCheckKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_stack_check_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_trap_id(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_3,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_trap_id(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_arguments_length_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleArgumentsLengthOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_arguments_length_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_8<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_5<T, U, V, W, X>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: ImplUsize<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_10(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bin_op(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_bin_op(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_atomic_word32_pair_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleAtomicWord32PairOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_atomic_word32_pair_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bigint_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBigIntBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_bigint_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bigint_comparison_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBigIntComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_bigint_comparison_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_bigint_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBigIntUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_bigint_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_block(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<*mut Block, *mut Block, BranchHint>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_block(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_tuple_11<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_tuple_11(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_change_or_deopt_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_change_or_deopt_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_comparison_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_comparison_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_untagged_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_untagged_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_js_primitive_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleJSPrimitiveKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_js_primitive_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_js_primitive_kind_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_js_primitive_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_convert_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleConvertOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_convert_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_double_array_min_max_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleDoubleArrayMinMaxOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_double_array_min_max_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_find_ordered_hash_entry_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFindOrderedHashEntryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_find_ordered_hash_entry_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_float_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFloatBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_float_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_float_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFloatUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_float_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_frame_constant_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFrameConstantOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_frame_constant_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_generic_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_generic_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_generic_unop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_generic_unop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_js_stack_check_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleJSStackCheckOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_js_stack_check_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_load_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleLoadOpKindWriteBarrierKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_load_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_load_op_kind_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleLoadOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_load_op_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_new_array_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleNewArrayOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_new_array_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_numeric_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleNumericKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_numeric_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_object_is_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleObjectIsOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_object_is_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_overflow_checked_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_overflow_checked_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_overflow_checked_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_overflow_checked_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_register_representation(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<RegisterRepresentation, BranchHint, SelectOpImplementation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_register_representation(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_register_representation_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_register_representation_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_register_representation_3(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_register_representation_3(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_register_representation_4(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_register_representation_4(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_same_value_op_mode(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSameValueOpMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_same_value_op_mode(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_shift_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_shift_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_extract_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_extract_lane_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_reduce_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ReduceOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_reduce_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_replace_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<Simd128ReplaceLaneOpKind, u8, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_replace_lane_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_replace_lane_op_kind_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_replace_lane_op_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_shift_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_shift_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_shuffle_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ShuffleOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_shuffle_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_splat_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128SplatOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_splat_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_ternary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128TernaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_ternary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_test_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128TestOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_test_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd128_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128UnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd128_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_shift_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256ShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_shift_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_splat_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256SplatOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_splat_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_ternary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256TernaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_ternary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256UnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_simd256_unpack_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd256UnpackOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_simd256_unpack_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_string_at_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleStringAtOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_string_at_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_string_comparison_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleStringComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_string_comparison_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_string_to_case_intl_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_string_to_case_intl_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_untagged_kind_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleUntaggedKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_untagged_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_try_change_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<TryChangeOpKind, FloatRepresentation, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_try_change_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word32_pair_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWord32PairBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word32_pair_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word64_add_sub128_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWord64AddSub128BinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word64_add_sub128_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word64_mul_wide_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWord64MulWideOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word64_mul_wide_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word_binop_deopt_on_overflow_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word_binop_deopt_on_overflow_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWordBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_word_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWordUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_word_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_value_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleValueTypeTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_value_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_usize(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: usize,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_usize::<_, FastHashVector<ConstVector<OpIndex>>>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_block_index_bool(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: BlockIndex,
    vs_3: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_2::<_, _, FastHashBlockIndex, FastHashVector<ConstVector<OpIndex>>>(
            vs, vs_2, vs_3,
        ),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_block_index_branch_hint(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_index::<_, FastHashVector<ConstVector<OpIndex>>>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_block_index_block_index(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const BlockIndex,
    vs_3: *const BlockIndex,
    vs_4: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_effect_handler(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_block_index_block_index_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: BlockIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_branch_hint(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_ts_call_descriptor(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const TSCallDescriptor,
    vs_3: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_op_index_op_index(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_opcode_opcode(v: *const Opcode, vs: ConstVector<OpIndex>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, FastHashVector<ConstVector<OpIndex>>, _, _>(vs),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_overflow_checked_binop_op_kind(
    v: OverflowCheckedBinopOpKind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<WordRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<OverflowCheckedBinopOpKind>).call_overflow_checked_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_overflow_checked_unary_op_kind(
    v: OverflowCheckedUnaryOpKind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<WordRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<OverflowCheckedUnaryOpKind>).call_overflow_checked_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_str(
    v: *const RegisterRepresentation,
    vs: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_4(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_i32(
    v: *const RegisterRepresentation,
    vs: i32,
    vs_2: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_i32_u8(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_branch_hint(
    v: RegisterRepresentation,
    vs: BranchHint,
    vs_2: SelectOpImplementation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_branch_hint_select_op_implementation(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_input_interpretation_check_for_minus_zero_mode(
    v: RegisterRepresentation,
    vs: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_2: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_input_interpretation_check_for_minus_zero_mode(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_input_interpretation_feedback_source(
    v: *const RegisterRepresentation,
    vs: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_input_interpretation_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_memory_representation(
    v: RegisterRepresentation,
    vs: MemoryRepresentation,
    vs_2: MemoryAccessKind,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_memory_representation_memory_access_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_register_representation(
    v: RegisterRepresentation,
    vs: RegisterRepresentation,
    vs_2: TaggedBitcastOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_register_representation_tagged_bitcast_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_register_representation_tagged_bitcast_op_kind(
    v: RegisterRepresentation,
    vs: TaggedBitcastOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tagged_bitcast_op_kind(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_same_value_op_mode(v: SameValueOpMode) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<SameValueOpMode>).call_same_value_op_mode(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_select_op_implementation(v: SelectOpImplementation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<SelectOpImplementation>).call_select_op_implementation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_shift_op_kind(v: ShiftOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<WordRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<ShiftOpKind>).call_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_binop_op_kind(v: Simd128BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128BinopOpKind>).call_simd128_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_extract_lane_op_kind(v: Simd128ExtractLaneOpKind, vs: u8) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8(vs),
        rt::zeroed!(fast_hash<Simd128ExtractLaneOpKind>).call_simd128_extract_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_lane_kind(v: *const LaneKind, vs: *const u8, vs_2: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_i32(vs, vs_2),
        rt::zeroed!(fast_hash<LaneKind>).call_lane_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_lane_memory_op_mode(
    v: *const Simd128LaneMemoryOpMode,
    vs: *const LoadOpKind,
    vs_2: *const LaneKind,
    vs_3: *const u8,
    vs_4: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_load_op_kind_lane_kind(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Simd128LaneMemoryOpMode>).call_simd128_lane_memory_op_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_load_pair_deinterleave_op_kind(
    v: Simd128LoadPairDeinterleaveOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128LoadPairDeinterleaveOpKind>).call_simd128_load_pair_deinterleave_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_transform_kind(
    v: *const Simd128LoadTransformOpTransformKind,
    vs: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<Simd128LoadTransformOpTransformKind>).call_transform_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_reduce_op_kind(v: Simd128ReduceOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128ReduceOpKind>).call_simd128_reduce_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_replace_lane_op_kind_u8(
    v: Simd128ReplaceLaneOpKind,
    vs: u8,
    vs_2: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_u8_u8(vs, vs_2),
        rt::zeroed!(fast_hash<Simd128ReplaceLaneOpKind>).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_replace_lane_op_kind_simd128_replace_lane_op_kind(
    v: Simd128ReplaceLaneOpKind,
    vs: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8(vs),
        rt::zeroed!(fast_hash<Simd128ReplaceLaneOpKind>).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_shift_op_kind(v: Simd128ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128ShiftOpKind>).call_simd128_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_shuffle_op_kind(
    v: *const Simd128ShuffleOpKind,
    vs: *const array<u8, 16>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, FastHashArray<array<u8, 16>>, _, _>(vs),
        rt::zeroed!(fast_hash<Simd128ShuffleOpKind>).call_simd128_shuffle_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_splat_op_kind(v: Simd128SplatOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128SplatOpKind>).call_simd128_splat_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_ternary_op_kind(v: Simd128TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128TernaryOpKind>).call_simd128_ternary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_test_op_kind(v: Simd128TestOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128TestOpKind>).call_simd128_test_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd128_unary_op_kind(v: Simd128UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128UnaryOpKind>).call_simd128_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_binop_op_kind(v: Simd256BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256BinopOpKind>).call_simd256_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_transform_kind_2(
    v: *const Simd256LoadTransformOpTransformKind,
    vs: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32(vs),
        rt::zeroed!(fast_hash<Simd256LoadTransformOpTransformKind>).call_transform_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_shift_op_kind(v: Simd256ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256ShiftOpKind>).call_simd256_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_splat_op_kind(v: Simd256SplatOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256SplatOpKind>).call_simd256_splat_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_ternary_op_kind(v: Simd256TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256TernaryOpKind>).call_simd256_ternary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_unary_op_kind(v: Simd256UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256UnaryOpKind>).call_simd256_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_simd256_unpack_op_kind(v: Simd256UnpackOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256UnpackOpKind>).call_simd256_unpack_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_at_op_kind(v: StringAtOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StringAtOpKind>).call_string_at_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_comparison_op_kind(v: StringComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<StringComparisonOpKind>).call_string_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_string_to_case_intl_op_kind(
    v: StringToCaseIntlOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_3::<LazyDeoptOnThrow>(vs),
        rt::zeroed!(fast_hash<StringToCaseIntlOpKind>).call_string_to_case_intl_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_struct_set_op_kind(v: StructSetOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StructSetOpKind>).call_struct_set_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_ts_call_descriptor(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<OpEffects>, _, _>(vs),
        FastHashTSCallDescriptor::call(&mut rt::zeroed!(FastHashTSCallDescriptor), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tagged_bitcast_op_kind(v: TaggedBitcastOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<TaggedBitcastOpKind>).call_tagged_bitcast_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_transition_and_store_array_element_op_kind(
    v: *const TransitionAndStoreArrayElementOpKind,
    vs: *const MaybeHandle<Map>,
    vs_2: MaybeHandle<Map>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_2::<_, _, FastHashMaybeHandle, _, _, FastHashMaybeHandle>(vs, vs_2),
        rt::zeroed!(fast_hash<TransitionAndStoreArrayElementOpKind>)
            .call_transition_and_store_array_element_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_input_assumptions_3(
    v: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<TruncateJSPrimitiveToUntaggedOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_untagged_kind_input_assumptions_2(
    v: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    vs: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_input_assumptions_3(vs),
        rt::zeroed!(fast_hash<TruncateJSPrimitiveToUntaggedOpUntaggedKind>).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_try_change_op_kind(
    v: TryChangeOpKind,
    vs: FloatRepresentation,
    vs_2: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<
            _,
            _,
            fast_hash<WordRepresentation>,
            fast_hash<FloatRepresentation>,
            _,
            _,
        >(vs, vs_2),
        rt::zeroed!(fast_hash<TryChangeOpKind>).call_try_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word32_pair_binop_op_kind(v: Word32PairBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word32PairBinopOpKind>).call_word32_pair_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word64_add_sub128_binop_op_kind(v: Word64AddSub128BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word64AddSub128BinopOpKind>).call_word64_add_sub128_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word64_mul_wide_op_kind(v: Word64MulWideOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word64MulWideOpKind>).call_word64_mul_wide_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_binop_deopt_on_overflow_op_kind(
    v: *const WordBinopDeoptOnOverflowOpKind,
    vs: *const WordRepresentation,
    vs_2: *const FeedbackSource,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_word_representation(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<WordBinopDeoptOnOverflowOpKind>).call_word_binop_deopt_on_overflow_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_binop_op_kind(v: WordBinopOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<WordRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<WordBinopOpKind>).call_word_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_representation(
    v: *const WordRepresentation,
    vs: *const FeedbackSource,
    vs_2: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_feedback_source_check_for_minus_zero_mode(vs, vs_2),
        rt::zeroed!(fast_hash<WordRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_word_unary_op_kind(v: WordUnaryOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<_, fast_hash<WordRepresentation>, _, _>(vs),
        rt::zeroed!(fast_hash<WordUnaryOpKind>).call_word_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_module_type_index_check_for_null(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_2: bool,
    vs_3: CheckForNull,
    vs_4: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_check_for_null(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_module_type_index_atomic_memory_order_optional(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_2: CheckForNull,
    vs_3: *const optional<u8>,
    vs_4: WriteBarrierKind,
    vs_5: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_atomic_memory_order_optional(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_module_type_index_atomic_memory_order(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_2: CheckForNull,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_i32_atomic_memory_order(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_module_type_index_module_type_index(
    v: ModuleTypeIndex,
    vs: u8,
    vs_2: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_bool(vs, vs_2),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_value_type_atomic_memory_order_optional(
    v: ValueType,
    vs: *const SharedFlag,
    vs_2: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_shared_flag_strong_alias_atomic_memory_order_optional(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_value_type_atomic_memory_order(
    v: ValueType,
    vs: *const SharedFlag,
    vs_2: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_shared_flag_strong_alias_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_value_type_value_type(v: ValueType, vs: TrapId) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_trap_id(vs),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

pub trait CallSwitchOpCase<T>: Sized {
    unsafe fn call(this: *mut Self, v: T) -> usize;
}

rt::forward!(*const i32 as FastHashCombineI32<i32, bool>: fast_hash_combine(v: Self, vs: i32, vs_2: bool) -> usize = fast_hash_combine_with_value_i32_bool_i32);
rt::forward!(i32 as FastHashCombineNameRef<ModuleTypeIndex, u8, bool, i32, ModuleTypeIndex, bool>: fast_hash_combine(v: Self, vs: ModuleTypeIndex, vs_2: u8, vs_3: bool) -> usize = fast_hash_combine_with_value_i32_u8);
rt::forward!(*const usize as FastHashCombineUsize<usize, Flags<CallDescriptorFlag, u32>>: fast_hash_combine(v: Self, vs: usize, vs_2: Flags<CallDescriptorFlag, u32>) -> usize = fast_hash_combine_with_value_usize_usize);
rt::forward!(*const Vector<SwitchOpCase> as FastHashCombineI32<*mut Block, BranchHint>: fast_hash_combine(v: Self, vs: *mut Block, vs_2: BranchHint) -> usize = fast_hash_combine_with_value_switch_op_case);
rt::forward!(*const NameRef as FastHashCombineNameRef<*const FeedbackSource, bool, *const LazyDeoptOnThrow, NameRef, FeedbackSource, LazyDeoptOnThrow>: fast_hash_combine(v: Self, vs: *const FeedbackSource, vs_2: bool, vs_3: *const LazyDeoptOnThrow) -> usize = fast_hash_combine_with_value_name_ref_feedback_source);
rt::forward!(ArraySetOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_value_array_set_op_kind);
rt::forward!(ChangeOpKind as FastHashCombineChangeOpKind<ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>: fast_hash_combine(v: Self, vs: ChangeOpAssumption, vs_2: RegisterRepresentation, vs_3: RegisterRepresentation) -> usize = fast_hash_combine_with_value_change_op_kind);
rt::forward!(ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind as FastHashCombineChangeOpKind<RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>: fast_hash_combine(v: Self, vs: RegisterRepresentation, vs_2: ConvertUntaggedToJSPrimitiveOpInputInterpretation, vs_3: CheckForMinusZeroMode) -> usize = fast_hash_combine_with_value_js_primitive_kind_register_representation);
rt::forward!(*const RegisterRepresentation as FastHashCombineUsize<i32, u8>: fast_hash_combine(v: Self, vs: i32, vs_2: u8) -> usize = fast_hash_combine_with_value_register_representation_i32);
rt::forward!(StructSetOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_value_struct_set_op_kind);

#[inline(always)]
pub unsafe fn fast_hash_range_op_index(mut first: *const OpIndex, last: *const OpIndex) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_value_with_arg::<_, _, FastHashOpIndex, fast_hash<usize>, _, _>(acc, *first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_str(mut first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> usize {
    let mut acc: usize = 0;
    while !eq_wrap_iter_wrap_iter(first, last) {
        acc = fast_hash_combine_with_value_usize_u8(acc, *first.deref());
        __wrap_iter::<*const u8>::inc(&raw mut first);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_effect_handler(mut first: *mut EffectHandler, last: *mut EffectHandler) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_value_usize_effect_handler(acc, first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_switch_op_case(mut first: *mut SwitchOpCase, last: *mut SwitchOpCase) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_value_usize_switch_op_case(&raw const acc, *first);
        first = first.add(1);
    }
    acc
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashVector<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl FastHashVector<ConstVector<OpIndex>> {
    #[inline(always)]
    pub unsafe fn call(self, v: ConstVector<OpIndex>) -> usize { fast_hash_range_op_index(v.begin(), v.end()) }
}

impl FastHashVector<Vector<EffectHandler>> {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector<EffectHandler>) -> usize { fast_hash_range_effect_handler(v.begin(), v.end()) }
}

impl FastHashVector<Vector<SwitchOpCase>> {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector<SwitchOpCase>) -> usize { fast_hash_range_switch_op_case(v.begin(), v.end()) }
}

rt::forward!(FastHashVector<ConstVector<OpIndex>> as Call<ConstVector<OpIndex>, (), ()>: call(this: Self, v: ConstVector<OpIndex>) -> usize = Self::call);
rt::forward!(FastHashVector<Vector<EffectHandler>> as Call<Vector<EffectHandler>, (), ()>: call(this: Self, v: Vector<EffectHandler>) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashHandle {
    pub _empty: u8,
}

impl FastHashHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle<FeedbackCell>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

rt::forward!(FastHashHandle as Call<Handle<FeedbackCell>, (), ()>: call(this: Self, v: Handle<FeedbackCell>) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashMaybeHandle {
    pub _empty: u8,
}

impl FastHashMaybeHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle<Map>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

rt::forward!(FastHashMaybeHandle as Call<MaybeHandle<Map>, (), ()>: call(this: Self, v: MaybeHandle<Map>) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashArray<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<const N: usize> FastHashArray<array<u8, N>> {
    #[inline(always)]
    pub unsafe fn call(self, v: *const array<u8, N>) -> usize { fast_hash_range_str(array::begin(v), array::end(v)) }
}

impl<const N: usize> Call<*const array<u8, N>, (), ()> for FastHashArray<array<u8, N>> {
    #[inline(always)]
    unsafe fn call(this: Self, v: *const array<u8, N>) -> usize { FastHashArray::<array<u8, N>>::call(this, v) }
}
