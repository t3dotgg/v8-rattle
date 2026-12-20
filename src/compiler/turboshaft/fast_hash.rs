// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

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
    tuple_1_6, tuple_4,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5, integer_sequence_7,
};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::{CheckMapsFlags, Flags};
use crate::src::base::hashing::{
    HashValueWithFlags, HashValueWithId, HashValueWithP, HashValueWithTransition, HashValueWithV, hash,
};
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
use crate::src::compiler::turboshaft::index::{BlockIndex, FastHashBlockIndex, FastHashOpIndex, OpIndex, V, Word32};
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
    TupleAllocationType, TupleArgumentsLengthOpKind, TupleAtomicWord32PairOpKind, TupleBool, TupleBoolTrapId,
    TupleCheckForNull, TupleComparisonOpKind, TupleConvertOpKind, TupleCreateArgumentsType, TupleFloatBinopOpKind,
    TupleFloatUnaryOpKind, TupleGenericBinopOpKind, TupleGenericUnopOpKind, TupleLazyDeoptOnThrow, TupleLoadOpKind,
    TupleNewArrayOpKind, TupleNumericKind, TupleObjectConversionLazyDeoptOnThrow, TupleObjectIsOpKind, TupleOpEffects,
    TupleOverflowCheckedBinopOpKind, TupleOverflowCheckedUnaryOpKind, TupleSharedFlag, TupleShiftOpKind,
    TupleSimd128ExtractLaneOpKind, TupleSimd128ReplaceLaneOpKind, TupleStringToCaseIntlOpKind, TupleStructType,
    TupleU16RegisterRepresentation, TupleUntaggedKind, TupleUntaggedKind_2, TupleValueTypeTrapId, TupleWordBinopOpKind,
    TupleWordUnaryOpKind, get_copy_allocation_type_0, get_copy_allocation_type_1, get_copy_arguments_length_op_kind_0,
    get_copy_arguments_length_op_kind_1, get_copy_atomic_word32_pair_op_kind_0, get_copy_atomic_word32_pair_op_kind_1,
    get_copy_bool_trap_id_0, get_copy_bool_trap_id_1, get_copy_check_for_null_0, get_copy_check_for_null_1,
    get_copy_comparison_op_kind_0, get_copy_comparison_op_kind_1, get_copy_convert_op_kind_0,
    get_copy_convert_op_kind_1, get_copy_create_arguments_type_0, get_copy_create_arguments_type_1,
    get_copy_float_binop_op_kind_0, get_copy_float_binop_op_kind_1, get_copy_float_unary_op_kind_0,
    get_copy_float_unary_op_kind_1, get_copy_generic_binop_op_kind_0, get_copy_generic_binop_op_kind_1,
    get_copy_generic_unop_op_kind_0, get_copy_generic_unop_op_kind_1, get_copy_lazy_deopt_on_throw,
    get_copy_load_op_kind_0_memory_representation, get_copy_load_op_kind_1_memory_representation,
    get_copy_load_op_kind_2, get_copy_load_op_kind_3, get_copy_load_op_kind_4, get_copy_load_op_kind_5,
    get_copy_load_op_kind_6, get_copy_load_op_kind_7, get_copy_new_array_op_kind_0, get_copy_new_array_op_kind_1,
    get_copy_numeric_kind_0, get_copy_numeric_kind_1, get_copy_object_conversion_0_lazy_deopt_on_throw,
    get_copy_object_conversion_1, get_copy_object_is_op_kind_0, get_copy_object_is_op_kind_1, get_copy_op_effects_0,
    get_copy_op_effects_1, get_copy_overflow_checked_binop_op_kind_0, get_copy_overflow_checked_binop_op_kind_1,
    get_copy_overflow_checked_unary_op_kind_0, get_copy_overflow_checked_unary_op_kind_1, get_copy_shared_flag_0,
    get_copy_shared_flag_1, get_copy_shift_op_kind_0, get_copy_shift_op_kind_1,
    get_copy_simd128_extract_lane_op_kind_0, get_copy_simd128_extract_lane_op_kind_1,
    get_copy_simd128_replace_lane_op_kind_0, get_copy_simd128_replace_lane_op_kind_1,
    get_copy_string_to_case_intl_op_kind_0, get_copy_string_to_case_intl_op_kind_1, get_copy_struct_type_0_i32,
    get_copy_struct_type_0_struct_type, get_copy_struct_type_1_i32, get_copy_struct_type_1_struct_type,
    get_copy_struct_type_2, get_copy_struct_type_3, get_copy_struct_type_4, get_copy_struct_type_5,
    get_copy_struct_type_6, get_copy_untagged_kind_0, get_copy_untagged_kind_0_2, get_copy_untagged_kind_1,
    get_copy_untagged_kind_1_2, get_copy_value_type_0_trap_id, get_copy_value_type_1, get_copy_word_binop_op_kind_0,
    get_copy_word_binop_op_kind_1, get_copy_word_unary_op_kind_0, get_copy_word_unary_op_kind_1,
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> fast_hash<T> {
    #[inline]
    pub unsafe fn call(self, v: T) -> usize
    where
        T: HashValueWithId,
    {
        rt::zeroed::<hash<T>>().call(v)
    }

    #[inline]
    pub unsafe fn call_2<U: Copy>(self, v: T) -> usize
    where
        T: HashValueWithV<U>,
    {
        rt::zeroed::<hash<T>>().call_3::<U>(v)
    }

    #[inline]
    pub unsafe fn call_6(self, v: *const T) -> usize
    where
        T: HashValueWithTransition,
    {
        rt::zeroed::<hash<T>>().call_5(v)
    }

    #[inline]
    pub unsafe fn call_4(self, v: *const T) -> usize
    where
        *const T: HashValueWithP,
    {
        rt::zeroed::<hash<T>>().call_2(v)
    }

    #[inline]
    pub unsafe fn call_5(self, v: *const T) -> usize { rt::zeroed::<hash<T>>().call_7(v) }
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

impl<T: Copy, U: Copy> fast_hash<Flags<T, U>> {
    #[inline]
    pub unsafe fn call_3(self, v: Flags<T, U>) -> usize
    where
        Flags<T, U>: HashValueWithFlags,
    {
        rt::zeroed::<hash<Flags<T, U>>>().call_8(v)
    }
}

impl<T: Copy> fast_hash<StrongAlias<T, bool>> {
    #[inline]
    pub unsafe fn call_3(self, v: *const StrongAlias<T, bool>) -> usize {
        rt::zeroed::<hash<StrongAlias<T, bool>>>().call_4::<T, bool>(v)
    }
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
    pub unsafe fn call_3(self, v: u32) -> usize { v as usize }
}

impl fast_hash<ObjectConversion> {
    #[inline]
    pub unsafe fn call_object_conversion(self, v: ObjectConversion) -> usize { v as usize }
}

impl fast_hash<RootIndex> {
    #[inline]
    pub unsafe fn call_root_index(self, v: RootIndex) -> usize { v as usize }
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

impl fast_hash<FloatRepresentation> {
    #[inline]
    pub unsafe fn call_float_representation(self, v: FloatRepresentation) -> usize {
        rt::zeroed!(hash<FloatRepresentation>).call_float_representation(v)
    }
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

impl fast_hash<RegisterRepresentation> {
    #[inline]
    pub unsafe fn call_register_representation(self, v: RegisterRepresentation) -> usize {
        rt::zeroed!(hash<RegisterRepresentation>).call_register_representation(v)
    }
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

impl fast_hash<V<Word32>> {
    #[inline]
    pub unsafe fn call_word32(self, v: V<Word32>) -> usize { rt::zeroed!(hash<V<Word32>>).call_word32(v) }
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

impl fast_hash<WordRepresentation> {
    #[inline]
    pub unsafe fn call_word_representation(self, v: WordRepresentation) -> usize {
        rt::zeroed!(hash<WordRepresentation>).call_word_representation(v)
    }
}

impl fast_hash<WordUnaryOpKind> {
    #[inline]
    pub unsafe fn call_word_unary_op_kind(self, v: WordUnaryOpKind) -> usize { v as usize }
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
            (rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(*optional::<u8>::deref(v)) << 1).wrapping_add(1)
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashTuple<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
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
    pub unsafe fn call_tuple(self, v: tuple_0) -> usize { self.impl_tuple(v, rt::zeroed!(integer_sequence_0<usize>)) }

    #[inline(always)]
    pub unsafe fn impl_tuple(self, v: tuple_0, p2: integer_sequence_0<usize>) -> usize { fast_hash_combine() }
}

impl FastHashTuple<TupleBoolTrapId> {
    #[inline]
    pub unsafe fn call_bool(self, v: *const TupleBoolTrapId) -> usize {
        self.impl_bool(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bool(self, v: *const TupleBoolTrapId, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_bool_trap_id(*get_copy_bool_trap_id_0(v), *get_copy_bool_trap_id_1(v))
    }
}

impl<T: Copy> FastHashTuple<T> {
    #[inline]
    pub unsafe fn call_tuple_4<U: Copy>(self, v: *const T) -> usize
    where
        U: HashValueWithId,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_tuple_0_3::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy, V: Copy, W: Copy>(self, v: *const T) -> usize
    where
        V: HashValueWithId,
        U: HashValueWithV<W>,
        *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
    {
        self.impl_ptr::<U, V, W>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call<U: Copy>(self, v: *const T) -> usize
    where
        U: FastHashCombine,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_tuple_5<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        V: FastHashCombine,
        U: HashValueWithId,
        *const T: GetU16<U, V> + GetU16_2<V, U>,
    {
        self.impl_tuple_2_2::<U, V>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_2<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        U: HashValueWithV<V>,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_tuple_0_2::<U, V>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_tuple_6<U: Copy>(self, v: *const T) -> usize
    where
        U: HashValueWithTransition,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_tuple_0_4::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_tuple_7<U: Copy>(self, v: *const T) -> usize
    where
        *const T: GetOperation<*const U, U>,
        *const U: HashValueWithP,
    {
        self.impl_tuple_0_5::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_tuple_3<U: Copy, V: Copy>(self, v: *const T) -> usize
    where
        *const U: FastHashCombineGrowFastElementsMode<V>,
        *const T: Get<U, V> + Get_2<V, U>,
    {
        self.impl_tuple_2::<U, V>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0_3<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        U: HashValueWithId,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_v::<U>(*<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_ptr<U: Copy, V: Copy, W: Copy>(self, v: *const T, p2: integer_sequence_2<usize>) -> usize
    where
        V: HashValueWithId,
        U: HashValueWithV<W>,
        *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
    {
        fast_hash_combine_with_v_ptr::<U, V, W>(
            *<*const T as GetTsCallDescriptor<U, V>>::get(v),
            *<*const T as GetTsCallDescriptor_2<V, U>>::get(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        U: FastHashCombine,
        *const T: GetOperation<*const U, U>,
    {
        <U as FastHashCombine>::fast_hash_combine(*<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2_2<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_2<usize>) -> usize
    where
        V: FastHashCombine,
        U: HashValueWithId,
        *const T: GetU16<U, V> + GetU16_2<V, U>,
    {
        fast_hash_combine_with_v_10::<U, V>(*<*const T as GetU16<U, V>>::get(v), *<*const T as GetU16_2<V, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0_2<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        U: HashValueWithV<V>,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_v_3::<U, V>(*<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0_4<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        U: HashValueWithTransition,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_v_6::<U>(<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn impl_tuple_0_5<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        *const T: GetOperation<*const U, U>,
        *const U: HashValueWithP,
    {
        fast_hash_combine_with_v_2::<U>(<*const T as GetOperation<*const U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2<U: Copy, V: Copy>(self, v: *const T, p2: integer_sequence_2<usize>) -> usize
    where
        *const U: FastHashCombineGrowFastElementsMode<V>,
        *const T: Get<U, V> + Get_2<V, U>,
    {
        <*const U as FastHashCombineGrowFastElementsMode<V>>::fast_hash_combine(
            <*const T as Get<U, V>>::get(v),
            <*const T as Get_2<V, U>>::get(v),
        )
    }
}

impl<T: Copy> FastHashTuple<tuple_1<*const T>> {
    #[inline]
    pub unsafe fn call_tuple(self, v: *const tuple_1<*const T>) -> usize {
        self.impl_tuple_0(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0(self, v: *const tuple_1<*const T>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_3::<*const T, T>(*get_copy_tuple_4::<T>(v))
    }
}

impl FastHashTuple<tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>> {
    #[inline]
    pub unsafe fn call_fast_api_call_parameters(
        self,
        v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
    ) -> usize {
        self.impl_fast_api_call_parameters(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_fast_api_call_parameters(
        self,
        v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_fast_api_call_parameters(
            *get_copy_0_tuple::<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>(v),
            *get_copy_1_tuple::<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>(v),
            get_copy_2_2::<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>(v),
        )
    }
}

impl FastHashTuple<TupleArrayType> {
    #[inline]
    pub unsafe fn call_array_type(self, v: *const TupleArrayType) -> usize {
        self.impl_array_type(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_array_type(self, v: *const TupleArrayType, p2: integer_sequence_4<usize>) -> usize {
        fast_hash_combine_with_v_array_type(
            *get_copy_0_3::<*const ArrayType, bool, optional<u8>, SharedFlag>(v),
            *get_copy_1_3::<*const ArrayType, bool, optional<u8>, SharedFlag>(v),
            get_copy_2_tuple::<*const ArrayType, bool, optional<u8>, SharedFlag>(v),
            get_copy_3_2::<*const ArrayType, bool, optional<u8>, SharedFlag>(v),
        )
    }
}

impl FastHashTuple<TupleStructTypeBool> {
    #[inline]
    pub unsafe fn call_struct_type(self, v: *const TupleStructTypeBool) -> usize {
        self.impl_struct_type(v, rt::zeroed!(integer_sequence_6))
    }

    #[inline(always)]
    pub unsafe fn impl_struct_type(self, v: *const TupleStructTypeBool, p2: integer_sequence_6) -> usize {
        fast_hash_combine_with_v_7::<
            *const StructType,
            *const ModuleTypeIndex,
            i32,
            bool,
            CheckForNull,
            *const optional<u8>,
            ModuleTypeIndex,
            bool,
            optional<u8>,
            ModuleTypeIndex,
            StructType,
        >(
            get_copy_0_6::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            get_copy_1_6::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_copy_2_6::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_copy_3_4::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_copy_4_2::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            get_copy_5::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
        )
    }
}

impl FastHashTuple<TupleStructTypeCheckForNull> {
    #[inline]
    pub unsafe fn call_struct_type(self, v: *const TupleStructTypeCheckForNull) -> usize {
        self.impl_struct_type(v, rt::zeroed!(integer_sequence_7<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_struct_type(
        self,
        v: *const TupleStructTypeCheckForNull,
        p2: integer_sequence_7<usize>,
    ) -> usize {
        fast_hash_combine_with_v_struct_type_i32(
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
    pub unsafe fn call_struct_type(self, v: *const TupleStructType) -> usize {
        self.impl_struct_type(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_struct_type(self, v: *const TupleStructType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_struct_type_struct_type(
            *get_copy_struct_type_0_struct_type(v),
            *get_copy_struct_type_1_struct_type(v),
        )
    }
}

impl FastHashTuple<tuple<i32, i32, bool>> {
    #[inline]
    pub unsafe fn call_i32(self, v: *const tuple<i32, i32, bool>) -> usize {
        self.impl_i32(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_i32(self, v: *const tuple<i32, i32, bool>, p2: integer_sequence<usize>) -> usize {
        fast_hash_combine_with_v_i32_i32_bool(
            get_copy_0_tuple::<i32, i32, bool>(v),
            *get_copy_1_tuple::<i32, i32, bool>(v),
            *get_copy_2_2::<i32, i32, bool>(v),
        )
    }
}

impl FastHashTuple<tuple<i32, RegisterRepresentation, *const i8>> {
    #[inline]
    pub unsafe fn call_i32(self, v: *const tuple<i32, RegisterRepresentation, *const i8>) -> usize {
        self.impl_i32(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_i32(
        self,
        v: *const tuple<i32, RegisterRepresentation, *const i8>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_i32_register_representation(
            get_copy_0_tuple::<i32, RegisterRepresentation, *const i8>(v),
            get_copy_1_tuple::<i32, RegisterRepresentation, *const i8>(v),
            *get_copy_2_2::<i32, RegisterRepresentation, *const i8>(v),
        )
    }
}

impl<const N: usize> FastHashTuple<TupleArray<array<u8, N>>> {
    #[inline]
    pub unsafe fn call_u8(self, v: *const TupleArray<array<u8, N>>) -> usize {
        self.impl_u8(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_u8(self, v: *const TupleArray<array<u8, N>>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_u8_array::<N>(get_copy_array::<u8, N>(v))
    }
}

impl FastHashTuple<TupleUsizeNameRef> {
    #[inline]
    pub unsafe fn call_usize(self, v: *const TupleUsizeNameRef) -> usize {
        self.impl_usize(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_usize(self, v: *const TupleUsizeNameRef, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_v_usize_bool(
            get_copy_0_5::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(v),
            get_copy_1_5::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(v),
            get_copy_2_5::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(v),
            *get_copy_3_tuple::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(v),
            get_copy_4_tuple::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(v),
        )
    }
}

impl FastHashTuple<tuple_1_4> {
    #[inline]
    pub unsafe fn call_usize(self, v: *const tuple_1_4) -> usize { self.impl_usize(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_usize(self, v: *const tuple_1_4, p2: integer_sequence_1) -> usize { *get_copy_tuple_5(v) }
}

impl FastHashTuple<TupleSharedFlag> {
    #[inline]
    pub unsafe fn call_shared_flag(self, v: *const TupleSharedFlag) -> usize {
        self.impl_shared_flag(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_shared_flag(self, v: *const TupleSharedFlag, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_shared_flag_strong_alias_bool(get_copy_shared_flag_0(v), *get_copy_shared_flag_1(v))
    }
}

impl FastHashTuple<TupleLazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call_lazy_deopt_on_throw(self, v: *const TupleLazyDeoptOnThrow) -> usize {
        self.impl_lazy_deopt_on_throw(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_lazy_deopt_on_throw(self, v: *const TupleLazyDeoptOnThrow, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(get_copy_lazy_deopt_on_throw(v))
    }
}

impl FastHashTupleSwitchOpCase {
    #[inline]
    pub unsafe fn call_switch_op_case(self, v: *const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>) -> usize {
        self.impl_switch_op_case(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_switch_op_case(
        self,
        v: *const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_switch_op_case(
            get_copy_0_tuple::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
            *get_copy_1_tuple::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
            *get_copy_2_2::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
        )
    }
}

impl FastHashTuple<TupleAllocationType> {
    #[inline]
    pub unsafe fn call_allocation_type(self, v: *const TupleAllocationType) -> usize {
        self.impl_allocation_type(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_allocation_type(self, v: *const TupleAllocationType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_allocation_type_allocation_alignment(
            *get_copy_allocation_type_0(v),
            *get_copy_allocation_type_1(v),
        )
    }
}

impl FastHashTuple<tuple_1_6> {
    #[inline]
    pub unsafe fn call_atomic_memory_order(self, v: *const tuple_1_6) -> usize {
        self.impl_atomic_memory_order(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_atomic_memory_order(self, v: *const tuple_1_6, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_atomic_memory_order(*get_copy_tuple_8(v))
    }
}

impl FastHashTuple<TupleCreateArgumentsType> {
    #[inline]
    pub unsafe fn call_create_arguments_type(self, v: *const TupleCreateArgumentsType) -> usize {
        self.impl_create_arguments_type(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_create_arguments_type(
        self,
        v: *const TupleCreateArgumentsType,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_create_arguments_type(
            get_copy_create_arguments_type_0(v),
            *get_copy_create_arguments_type_1(v),
        )
    }
}

impl FastHashTuple<tuple_1_5> {
    #[inline]
    pub unsafe fn call_tuple(self, v: *const tuple_1_5) -> usize {
        self.impl_tuple_0(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0(self, v: *const tuple_1_5, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_5(*get_copy_tuple_3(v))
    }
}

impl FastHashTuple<TupleObjectConversionLazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call_object_conversion(self, v: *const TupleObjectConversionLazyDeoptOnThrow) -> usize {
        self.impl_object_conversion(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_object_conversion(
        self,
        v: *const TupleObjectConversionLazyDeoptOnThrow,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_object_conversion(
            *get_copy_object_conversion_0_lazy_deopt_on_throw(v),
            get_copy_object_conversion_1(v),
        )
    }
}

impl FastHashTupleMapRef {
    #[inline]
    pub unsafe fn call_map_ref(self, v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>) -> usize {
        self.impl_map_ref(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_map_ref(
        self,
        v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_map_ref(
            get_copy_0_tuple::<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>(v),
            get_copy_1_tuple::<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>(v),
            get_copy_2_2::<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<TupleCheckForNull> {
    #[inline]
    pub unsafe fn call_check_for_null(self, v: *const TupleCheckForNull) -> usize {
        self.impl_check_for_null(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_check_for_null(self, v: *const TupleCheckForNull, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_check_for_null_shared_flag(*get_copy_check_for_null_0(v), get_copy_check_for_null_1(v))
    }
}

impl FastHashTuple<TupleNameRefWeakHomomorphicFixedArrayRef> {
    #[inline]
    pub unsafe fn call_name_ref(self, v: *const TupleNameRefWeakHomomorphicFixedArrayRef) -> usize {
        self.impl_name_ref(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_name_ref(
        self,
        v: *const TupleNameRefWeakHomomorphicFixedArrayRef,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_v_name_ref_weak_homomorphic_fixed_array_ref(
            get_copy_0_5::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_copy_1_5::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_copy_2_5::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_copy_3_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_copy_4_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<tuple_1_3> {
    #[inline]
    pub unsafe fn call_trap_id(self, v: *const tuple_1_3) -> usize {
        self.impl_trap_id(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_trap_id(self, v: *const tuple_1_3, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_v_trap_id(*get_copy_tuple_6(v))
    }
}

impl FastHashTuple<TupleArgumentsLengthOpKind> {
    #[inline]
    pub unsafe fn call_arguments_length_op_kind(self, v: *const TupleArgumentsLengthOpKind) -> usize {
        self.impl_arguments_length_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_arguments_length_op_kind(
        self,
        v: *const TupleArgumentsLengthOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_arguments_length_op_kind(
            get_copy_arguments_length_op_kind_0(v),
            *get_copy_arguments_length_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleBinOpStructType> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: *const TupleBinOpStructType) -> usize {
        self.impl_bin_op(v, rt::zeroed!(integer_sequence_6))
    }

    #[inline(always)]
    pub unsafe fn impl_bin_op(self, v: *const TupleBinOpStructType, p2: integer_sequence_6) -> usize {
        fast_hash_combine_with_v_bin_op_struct_type(
            get_copy_0_6::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            get_copy_1_6::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            get_copy_2_6::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            *get_copy_3_4::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            *get_copy_4_2::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            *get_copy_5::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
        )
    }
}

impl FastHashTuple<TupleBinOpRegisterRepresentation> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: *const TupleBinOpRegisterRepresentation) -> usize {
        self.impl_bin_op(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bin_op(
        self,
        v: *const TupleBinOpRegisterRepresentation,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_v_bin_op_register_representation(
            *get_copy_0_5::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_copy_1_5::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_copy_2_5::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_copy_3_tuple::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_copy_4_tuple::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
        )
    }
}

impl FastHashTupleBinOp {
    #[inline]
    pub unsafe fn call_bin_op(
        self,
        v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
    ) -> usize {
        self.impl_bin_op(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bin_op(
        self,
        v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_v_bin_op_value_type(
            *get_copy_0_3::<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>(v),
            *get_copy_1_3::<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>(v),
            get_copy_2_tuple::<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>(v),
            *get_copy_3_2::<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>(v),
        )
    }
}

impl FastHashTuple<TupleAtomicWord32PairOpKind> {
    #[inline]
    pub unsafe fn call_atomic_word32_pair_op_kind(self, v: *const TupleAtomicWord32PairOpKind) -> usize {
        self.impl_atomic_word32_pair_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_atomic_word32_pair_op_kind(
        self,
        v: *const TupleAtomicWord32PairOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_atomic_word32_pair_op_kind(
            get_copy_atomic_word32_pair_op_kind_0(v),
            *get_copy_atomic_word32_pair_op_kind_1(v),
        )
    }
}

impl FastHashTupleBlock {
    #[inline]
    pub unsafe fn call_block(self, v: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>) -> usize {
        self.impl_block(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_block(
        self,
        v: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_block_effect_handler(
            get_copy_0_tuple::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
            get_copy_1_tuple::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
            *get_copy_2_2::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
        )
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
        fast_hash_combine_with_v_block_branch_hint(
            get_copy_0_tuple::<*mut Block, *mut Block, BranchHint>(v),
            *get_copy_1_tuple::<*mut Block, *mut Block, BranchHint>(v),
            *get_copy_2_2::<*mut Block, *mut Block, BranchHint>(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> FastHashTuple<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn call_tuple(self, v: *const tuple_4<T, U, V, W>) -> usize
    where
        T: FastHashCombineChangeOpKind<U, V, W>,
    {
        self.impl_tuple_4(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_4(self, v: *const tuple_4<T, U, V, W>, p2: integer_sequence_4<usize>) -> usize
    where
        T: FastHashCombineChangeOpKind<U, V, W>,
    {
        <T as FastHashCombineChangeOpKind<U, V, W>>::fast_hash_combine(
            *get_copy_0_3::<T, U, V, W>(v),
            *get_copy_1_3::<T, U, V, W>(v),
            *get_copy_2_tuple::<T, U, V, W>(v),
            *get_copy_3_2::<T, U, V, W>(v),
        )
    }
}

impl FastHashTuple<tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>> {
    #[inline]
    pub unsafe fn call_change_or_deopt_op_kind(
        self,
        v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
    ) -> usize {
        self.impl_change_or_deopt_op_kind(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_change_or_deopt_op_kind(
        self,
        v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_change_or_deopt_op_kind(
            get_copy_0_tuple::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
            get_copy_1_tuple::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
            get_copy_2_2::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<TupleComparisonOpKind> {
    #[inline]
    pub unsafe fn call_comparison_op_kind(self, v: *const TupleComparisonOpKind) -> usize {
        self.impl_comparison_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_comparison_op_kind(
        self,
        v: *const TupleComparisonOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_comparison_op_kind(
            *get_copy_comparison_op_kind_0(v),
            *get_copy_comparison_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleUntaggedKind> {
    #[inline]
    pub unsafe fn call_untagged_kind(self, v: *const TupleUntaggedKind) -> usize {
        self.impl_untagged_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_untagged_kind(self, v: *const TupleUntaggedKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_untagged_kind_input_assumptions(
            *get_copy_untagged_kind_0(v),
            *get_copy_untagged_kind_1(v),
        )
    }
}

impl FastHashTupleJSPrimitiveKindUntaggedKind {
    #[inline]
    pub unsafe fn call_js_primitive_kind(
        self,
        v: *const tuple_4<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
        >,
    ) -> usize {
        self.impl_js_primitive_kind(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_js_primitive_kind(
        self,
        v: *const tuple_4<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
        >,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_v_js_primitive_kind_untagged_kind(
            get_copy_0_3::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_copy_1_3::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_copy_2_tuple::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_copy_3_2::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
        )
    }
}

impl FastHashTuple<TupleConvertOpKind> {
    #[inline]
    pub unsafe fn call_convert_op_kind(self, v: *const TupleConvertOpKind) -> usize {
        self.impl_convert_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_convert_op_kind(self, v: *const TupleConvertOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_convert_op_kind_convert_op_kind(
            *get_copy_convert_op_kind_0(v),
            *get_copy_convert_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleFloatBinopOpKind> {
    #[inline]
    pub unsafe fn call_float_binop_op_kind(self, v: *const TupleFloatBinopOpKind) -> usize {
        self.impl_float_binop_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_float_binop_op_kind(
        self,
        v: *const TupleFloatBinopOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_float_binop_op_kind(
            *get_copy_float_binop_op_kind_0(v),
            *get_copy_float_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleFloatUnaryOpKind> {
    #[inline]
    pub unsafe fn call_float_unary_op_kind(self, v: *const TupleFloatUnaryOpKind) -> usize {
        self.impl_float_unary_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_float_unary_op_kind(
        self,
        v: *const TupleFloatUnaryOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_float_unary_op_kind(
            *get_copy_float_unary_op_kind_0(v),
            *get_copy_float_unary_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleGenericBinopOpKind> {
    #[inline]
    pub unsafe fn call_generic_binop_op_kind(self, v: *const TupleGenericBinopOpKind) -> usize {
        self.impl_generic_binop_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_generic_binop_op_kind(
        self,
        v: *const TupleGenericBinopOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_generic_binop_op_kind(
            *get_copy_generic_binop_op_kind_0(v),
            get_copy_generic_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleGenericUnopOpKind> {
    #[inline]
    pub unsafe fn call_generic_unop_op_kind(self, v: *const TupleGenericUnopOpKind) -> usize {
        self.impl_generic_unop_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_generic_unop_op_kind(
        self,
        v: *const TupleGenericUnopOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_generic_unop_op_kind(
            *get_copy_generic_unop_op_kind_0(v),
            get_copy_generic_unop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, CppHeapPointerTagRange, i32>> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>) -> usize {
        self.impl_load_op_kind(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_load_op_kind(
        self,
        v: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_load_op_kind_trusted_pointer_tag_range(
            get_copy_0_tuple::<LoadOpKind, CppHeapPointerTagRange, i32>(v),
            get_copy_1_tuple::<LoadOpKind, CppHeapPointerTagRange, i32>(v),
            *get_copy_2_2::<LoadOpKind, CppHeapPointerTagRange, i32>(v),
        )
    }
}

impl FastHashTuple<TupleLoadOpKindWriteBarrierKind> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleLoadOpKindWriteBarrierKind) -> usize {
        self.impl_load_op_kind(v, rt::zeroed!(integer_sequence_8))
    }

    #[inline(always)]
    pub unsafe fn impl_load_op_kind(self, v: *const TupleLoadOpKindWriteBarrierKind, p2: integer_sequence_8) -> usize {
        fast_hash_combine_with_v_load_op_kind_memory_representation(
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

impl FastHashTuple<TupleLoadOpKindRegisterRepresentation> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleLoadOpKindRegisterRepresentation) -> usize {
        self.impl_load_op_kind(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_load_op_kind(
        self,
        v: *const TupleLoadOpKindRegisterRepresentation,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_v_9::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
            get_copy_0_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            get_copy_1_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            get_copy_2_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            *get_copy_3_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            *get_copy_4_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>> {
    #[inline]
    pub unsafe fn call_load_op_kind(
        self,
        v: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
    ) -> usize {
        self.impl_load_op_kind(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_load_op_kind(
        self,
        v: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_load_op_kind_transform_kind(
            get_copy_0_tuple::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
            get_copy_1_tuple::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
            *get_copy_2_2::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
        )
    }
}

impl FastHashTuple<tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>> {
    #[inline]
    pub unsafe fn call_load_op_kind(
        self,
        v: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
    ) -> usize {
        self.impl_load_op_kind(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_load_op_kind(
        self,
        v: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_load_op_kind_transform_kind_2(
            get_copy_0_tuple::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
            get_copy_1_tuple::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
            *get_copy_2_2::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
        )
    }
}

impl FastHashTuple<TupleNewArrayOpKind> {
    #[inline]
    pub unsafe fn call_new_array_op_kind(self, v: *const TupleNewArrayOpKind) -> usize {
        self.impl_new_array_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_new_array_op_kind(self, v: *const TupleNewArrayOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_new_array_op_kind(*get_copy_new_array_op_kind_0(v), *get_copy_new_array_op_kind_1(v))
    }
}

impl FastHashTuple<TupleNumericKind> {
    #[inline]
    pub unsafe fn call_numeric_kind(self, v: *const TupleNumericKind) -> usize {
        self.impl_numeric_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_numeric_kind(self, v: *const TupleNumericKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_numeric_kind(*get_copy_numeric_kind_0(v), *get_copy_numeric_kind_1(v))
    }
}

impl FastHashTuple<TupleObjectIsOpKind> {
    #[inline]
    pub unsafe fn call_object_is_op_kind(self, v: *const TupleObjectIsOpKind) -> usize {
        self.impl_object_is_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_object_is_op_kind(self, v: *const TupleObjectIsOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_object_is_op_kind(*get_copy_object_is_op_kind_0(v), *get_copy_object_is_op_kind_1(v))
    }
}

impl FastHashTuple<TupleOpEffects> {
    #[inline]
    pub unsafe fn call_op_effects(self, v: *const TupleOpEffects) -> usize {
        self.impl_op_effects(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_op_effects(self, v: *const TupleOpEffects, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_op_effects(*get_copy_op_effects_0(v), *get_copy_op_effects_1(v))
    }
}

impl FastHashTuple<TupleOverflowCheckedBinopOpKind> {
    #[inline]
    pub unsafe fn call_overflow_checked_binop_op_kind(self, v: *const TupleOverflowCheckedBinopOpKind) -> usize {
        self.impl_overflow_checked_binop_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_overflow_checked_binop_op_kind(
        self,
        v: *const TupleOverflowCheckedBinopOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_overflow_checked_binop_op_kind(
            *get_copy_overflow_checked_binop_op_kind_0(v),
            *get_copy_overflow_checked_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleOverflowCheckedUnaryOpKind> {
    #[inline]
    pub unsafe fn call_overflow_checked_unary_op_kind(self, v: *const TupleOverflowCheckedUnaryOpKind) -> usize {
        self.impl_overflow_checked_unary_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_overflow_checked_unary_op_kind(
        self,
        v: *const TupleOverflowCheckedUnaryOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_overflow_checked_unary_op_kind(
            *get_copy_overflow_checked_unary_op_kind_0(v),
            *get_copy_overflow_checked_unary_op_kind_1(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashTuple<tuple<T, U, V>> {
    #[inline]
    pub unsafe fn call_tuple(self, v: *const tuple<T, U, V>) -> usize
    where
        T: FastHashCombineSimd128ReplaceLaneOpKind<U, V>,
    {
        self.impl_tuple_3(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_3(self, v: *const tuple<T, U, V>, p2: integer_sequence<usize>) -> usize
    where
        T: FastHashCombineSimd128ReplaceLaneOpKind<U, V>,
    {
        <T as FastHashCombineSimd128ReplaceLaneOpKind<U, V>>::fast_hash_combine(
            *get_copy_0_tuple::<T, U, V>(v),
            *get_copy_1_tuple::<T, U, V>(v),
            *get_copy_2_2::<T, U, V>(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>> {
    #[inline]
    pub unsafe fn call_register_representation(
        self,
        v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
    ) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_register_representation_input_interpretation_feedback_source(
            get_copy_0_tuple::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
            get_copy_1_tuple::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
            get_copy_2_2::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<tuple<RegisterRepresentation, Type, bool>> {
    #[inline]
    pub unsafe fn call_register_representation(self, v: *const tuple<RegisterRepresentation, Type, bool>) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const tuple<RegisterRepresentation, Type, bool>,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_register_representation_type(
            *get_copy_0_tuple::<RegisterRepresentation, Type, bool>(v),
            get_copy_1_tuple::<RegisterRepresentation, Type, bool>(v),
            *get_copy_2_2::<RegisterRepresentation, Type, bool>(v),
        )
    }
}

impl FastHashTuple<TupleShiftOpKind> {
    #[inline]
    pub unsafe fn call_shift_op_kind(self, v: *const TupleShiftOpKind) -> usize {
        self.impl_shift_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_shift_op_kind(self, v: *const TupleShiftOpKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_shift_op_kind(*get_copy_shift_op_kind_0(v), *get_copy_shift_op_kind_1(v))
    }
}

impl FastHashTuple<TupleSimd128ExtractLaneOpKind> {
    #[inline]
    pub unsafe fn call_simd128_extract_lane_op_kind(self, v: *const TupleSimd128ExtractLaneOpKind) -> usize {
        self.impl_simd128_extract_lane_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_simd128_extract_lane_op_kind(
        self,
        v: *const TupleSimd128ExtractLaneOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_simd128_extract_lane_op_kind(
            *get_copy_simd128_extract_lane_op_kind_0(v),
            *get_copy_simd128_extract_lane_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleSimd128LaneMemoryOpMode> {
    #[inline]
    pub unsafe fn call_simd128_lane_memory_op_mode(self, v: *const TupleSimd128LaneMemoryOpMode) -> usize {
        self.impl_simd128_lane_memory_op_mode(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_simd128_lane_memory_op_mode(
        self,
        v: *const TupleSimd128LaneMemoryOpMode,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_v_simd128_lane_memory_op_mode(
            get_copy_0_5::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_copy_1_5::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_copy_2_5::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_copy_3_tuple::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            *get_copy_4_tuple::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
        )
    }
}

impl FastHashTuple<TupleSimd128ReplaceLaneOpKind> {
    #[inline]
    pub unsafe fn call_simd128_replace_lane_op_kind(self, v: *const TupleSimd128ReplaceLaneOpKind) -> usize {
        self.impl_simd128_replace_lane_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_simd128_replace_lane_op_kind(
        self,
        v: *const TupleSimd128ReplaceLaneOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_simd128_replace_lane_op_kind_simd128_replace_lane_op_kind(
            *get_copy_simd128_replace_lane_op_kind_0(v),
            *get_copy_simd128_replace_lane_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleStringToCaseIntlOpKind> {
    #[inline]
    pub unsafe fn call_string_to_case_intl_op_kind(self, v: *const TupleStringToCaseIntlOpKind) -> usize {
        self.impl_string_to_case_intl_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_string_to_case_intl_op_kind(
        self,
        v: *const TupleStringToCaseIntlOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_string_to_case_intl_op_kind(
            *get_copy_string_to_case_intl_op_kind_0(v),
            get_copy_string_to_case_intl_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleTransitionAndStoreArrayElementOpKind> {
    #[inline]
    pub unsafe fn call_transition_and_store_array_element_op_kind(
        self,
        v: *const TupleTransitionAndStoreArrayElementOpKind,
    ) -> usize {
        self.impl_transition_and_store_array_element_op_kind(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_transition_and_store_array_element_op_kind(
        self,
        v: *const TupleTransitionAndStoreArrayElementOpKind,
        p2: integer_sequence<usize>,
    ) -> usize {
        fast_hash_combine_with_v_transition_and_store_array_element_op_kind(
            get_copy_0_tuple::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
            get_copy_1_tuple::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
            *get_copy_2_2::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
        )
    }
}

impl FastHashTuple<TupleUntaggedKind_2> {
    #[inline]
    pub unsafe fn call_untagged_kind(self, v: *const TupleUntaggedKind_2) -> usize {
        self.impl_untagged_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_untagged_kind(self, v: *const TupleUntaggedKind_2, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_untagged_kind_input_assumptions_2(
            *get_copy_untagged_kind_0_2(v),
            *get_copy_untagged_kind_1_2(v),
        )
    }
}

impl FastHashTupleWordBinopDeoptOnOverflowOpKind {
    #[inline]
    pub unsafe fn call_word_binop_deopt_on_overflow_op_kind(
        self,
        v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
    ) -> usize {
        self.impl_word_binop_deopt_on_overflow_op_kind(v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_binop_deopt_on_overflow_op_kind(
        self,
        v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind(
            get_copy_0_3::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            get_copy_1_3::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            get_copy_2_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            *get_copy_3_2::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
        )
    }
}

impl FastHashTuple<TupleWordBinopOpKind> {
    #[inline]
    pub unsafe fn call_word_binop_op_kind(self, v: *const TupleWordBinopOpKind) -> usize {
        self.impl_word_binop_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_binop_op_kind(
        self,
        v: *const TupleWordBinopOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_binop_op_kind(
            *get_copy_word_binop_op_kind_0(v),
            *get_copy_word_binop_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleWordUnaryOpKind> {
    #[inline]
    pub unsafe fn call_word_unary_op_kind(self, v: *const TupleWordUnaryOpKind) -> usize {
        self.impl_word_unary_op_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_unary_op_kind(
        self,
        v: *const TupleWordUnaryOpKind,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_unary_op_kind(
            *get_copy_word_unary_op_kind_0(v),
            *get_copy_word_unary_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder> {
    #[inline]
    pub unsafe fn call_value_type(self, v: *const TupleValueTypeSharedFlagAtomicMemoryOrder) -> usize {
        self.impl_value_type(v, rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_value_type(
        self,
        v: *const TupleValueTypeSharedFlagAtomicMemoryOrder,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_v_value_type_atomic_memory_order_optional(
            *get_copy_0_5::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            get_copy_1_5::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            get_copy_2_5::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            *get_copy_3_tuple::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            *get_copy_4_tuple::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
        )
    }
}

impl FastHashTuple<TupleValueTypeTrapId> {
    #[inline]
    pub unsafe fn call_value_type(self, v: *const TupleValueTypeTrapId) -> usize {
        self.impl_value_type(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_value_type(self, v: *const TupleValueTypeTrapId, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_value_type_value_type(*get_copy_value_type_0_trap_id(v), *get_copy_value_type_1(v))
    }
}

pub trait FastHashCombine: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

pub trait FastHashCombineGrowFastElementsMode<Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0) -> usize;
}

pub trait FastHashCombineChangeOpKind<Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1, vs_3: Ts2) -> usize;
}

pub trait FastHashCombineSimd128ReplaceLaneOpKind<Ts0, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1) -> usize;
}

pub trait GetTsCallDescriptor<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait GetU16<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait Get<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait GetTsCallDescriptor_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

pub trait GetU16_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

pub trait Get_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_atomic_memory_order(
    v: bool,
    vs: *const optional<u8>,
    vs_2: *const SharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_shared_flag(vs, vs_2),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_lazy_deopt_on_throw(v: bool, vs: *const LazyDeoptOnThrow) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_bytecode_offset(v: *const bool, vs: BytecodeOffset) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<BytecodeOffset>(vs), rt::zeroed!(fast_hash<bool>).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_10<T: Copy, Ts0: Copy>(v: T, vs: Ts0) -> usize
where
    Ts0: FastHashCombine,
    T: HashValueWithId,
{
    fast_hash_combine_with_acc(<Ts0 as FastHashCombine>::fast_hash_combine(vs), rt::zeroed::<fast_hash<T>>().call(v))
}

pub trait FastHashCombineBool<Ts0, T, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_check_for_null(
    v: bool,
    vs: CheckForNull,
    vs_2: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_atomic_memory_order_optional(vs, vs_2),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_feedback_source(v: *const bool, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_2::<FeedbackSource>(vs), rt::zeroed!(fast_hash<bool>).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_trap_id(v: bool, vs: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_trap_id(vs), rt::zeroed!(fast_hash<bool>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v<T: Copy>(v: T) -> usize
where
    T: HashValueWithId,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_3<T: Copy, U: Copy>(v: T) -> usize
where
    T: HashValueWithV<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_fast_api_call_parameters(
    v: *const FastApiCallParameters,
    vs: RegisterRepresentation,
    vs_2: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_lazy_deopt_on_throw(vs, vs_2),
        rt::zeroed!(fast_hash<*const FastApiCallParameters>).call_2::<FastApiCallParameters>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_ptr<T: Copy, Ts0: Copy, U: Copy>(v: T, vs: Ts0) -> usize
where
    Ts0: HashValueWithId,
    T: HashValueWithV<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<Ts0>(vs), rt::zeroed::<fast_hash<T>>().call_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_array_type(
    v: *const ArrayType,
    vs: bool,
    vs_2: *const optional<u8>,
    vs_3: *const SharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_atomic_memory_order(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<*const ArrayType>).call_2::<ArrayType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_7<
    T: Copy,
    U: Copy,
    Ts1: Copy,
    V: Copy,
    Ts3: Copy,
    W: Copy,
    Ts0: Copy,
    Ts2: Copy,
    Ts4: Copy,
    X: Copy,
    Y: Copy,
>(
    v: *const T,
    vs: U,
    vs_2: Ts1,
    vs_3: V,
    vs_4: Ts3,
    vs_5: W,
) -> usize
where
    U: FastHashCombineStructType<Ts1, V, Ts3, W, Ts0, Ts1, Ts2, Ts4, X>,
    T: HashValueWithV<Y>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombineStructType<Ts1, V, Ts3, W, Ts0, Ts1, Ts2, Ts4, X>>::fast_hash_combine(
            vs, vs_2, vs_3, vs_4, vs_5,
        ),
        rt::zeroed::<fast_hash<T>>().call_2::<Y>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_i32(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_2: i32,
    vs_3: CheckForNull,
    vs_4: *const optional<u8>,
    vs_5: WriteBarrierKind,
    vs_6: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_7::<
            ModuleTypeIndex,
            i32,
            CheckForNull,
            *const optional<u8>,
            WriteBarrierKind,
            StructSetOpKind,
            i32,
            optional<u8>,
            StructSetOpKind,
            (),
            ModuleTypeIndex,
        >(vs, vs_2, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null<
    T: Copy,
    U: Copy,
    Ts1: Copy,
    V: Copy,
    Ts0: Copy,
    Ts3: Copy,
    W: Copy,
>(
    v: *const T,
    vs: U,
    vs_2: Ts1,
    vs_3: CheckForNull,
    vs_4: V,
) -> usize
where
    U: FastHashCombineI32I32<Ts1, CheckForNull, V, Ts0, Ts3>,
    T: HashValueWithV<W>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombineI32I32<Ts1, CheckForNull, V, Ts0, Ts3>>::fast_hash_combine(vs, vs_2, vs_3, vs_4),
        rt::zeroed::<fast_hash<T>>().call_2::<W>(*v),
    )
}

pub trait FastHashCombineStructType<T, U, Ts2, V, T_2, Ts0, Ts1, Ts3, W>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_2: U, vs_3: Ts2, vs_4: V) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_struct_type(v: *const StructType, vs: ModuleTypeIndex) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_3::<ModuleTypeIndex, ModuleTypeIndex>(vs),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32<Ts0: Copy, Ts1: Copy, T: Copy, Ts2: Copy>(
    v: i32,
    vs: Ts0,
    vs_2: Ts1,
    vs_3: T,
) -> usize
where
    Ts0: FastHashCombineBool<Ts1, T, Ts2>,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombineBool<Ts1, T, Ts2>>::fast_hash_combine(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

pub trait FastHashCombineI32I32<Ts0, Ts1, T, T_2, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1, vs_3: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_bool_feedback_source(
    v: *const i32,
    vs: *const bool,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_bool_i32(v: i32, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_i32_bool(v: *const i32, vs: i32, vs_2: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_bool_i32(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_u8(v: i32, vs: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_u8(vs), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_usize(v: i32, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_check_for_null_optional(
    v: i32,
    vs: CheckForNull,
    vs_2: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_struct_set_op_kind(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_check_for_null(v: i32, vs: CheckForNull, vs_2: AtomicMemoryOrder) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_block(v: *const i32, vs: *mut Block) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_3::<*mut Block, Block>(vs),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_block_index(v: i32, vs: BlockIndex, vs_2: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_register_representation(
    v: *const i32,
    vs: *const RegisterRepresentation,
    vs_2: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_str(vs, vs_2),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_module_type_index(
    v: i32,
    vs: ModuleTypeIndex,
    vs_2: u8,
    vs_3: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_module_type_index_u8(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_i32(v: i32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_array<const N: usize>(v: *const array<u8, N>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashArray<array<u8, N>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_i32(
    v: *const optional<u8>,
    vs: i32,
    vs_2: u8,
    vs_3: bool,
    vs_4: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32::<u8, bool, TrustedPointerTag, TrustedPointerTag>(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_shared_flag(
    v: *const optional<u8>,
    vs: *const SharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<SharedFlagTag>(vs),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind<Ts1: Copy>(
    v: *const optional<u8>,
    vs: WriteBarrierKind,
    vs_2: Ts1,
) -> usize
where
    Ts1: FastHashCombineArraySetOpKind,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_write_barrier_kind::<Ts1>(vs, vs_2),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_atomic_memory_order(
    v: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashOptional).call(v))
}

pub trait FastHashCombineI32<T, U>: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_12(v: tuple_0) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_0>).call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_tuple(v: *const TupleBoolTrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBoolTrapId>).call_bool(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_2<T: Copy, U: Copy>(v: *const T) -> usize
where
    U: HashValueWithId,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_4::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_4<T: Copy>(v: *const tuple_1<*const T>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_1<*const T>>>().call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_fast_api_call_parameters_tuple(
    v: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>>)
            .call_fast_api_call_parameters(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_ptr_tuple<T: Copy, U: Copy, V: Copy, W: Copy>(v: *const T) -> usize
where
    V: HashValueWithId,
    U: HashValueWithV<W>,
    *const T: GetTsCallDescriptor<U, V> + GetTsCallDescriptor_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_ptr::<U, V, W>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_array_type_tuple(v: *const TupleArrayType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleArrayType>).call_array_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_tuple(v: *const TupleStructTypeBool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStructTypeBool>).call_struct_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_tuple_2(v: *const TupleStructTypeCheckForNull) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleStructTypeCheckForNull>).call_struct_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_tuple_3(v: *const TupleStructType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStructType>).call_struct_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_tuple(v: *const tuple<i32, i32, bool>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple<i32, i32, bool>>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_tuple_2(v: *const tuple<i32, RegisterRepresentation, *const i8>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<i32, RegisterRepresentation, *const i8>>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple<T: Copy, U: Copy>(v: *const T) -> usize
where
    U: FastHashCombine,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_tuple<const N: usize>(v: *const TupleArray<array<u8, N>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<TupleArray<array<u8, N>>>>().call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_tuple(v: *const TupleUsizeNameRef) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleUsizeNameRef>).call_usize(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_tuple_2(v: *const tuple_1_4) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_4>).call_usize(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_3<T: Copy, U: Copy, V: Copy>(v: *const T) -> usize
where
    V: FastHashCombine,
    U: HashValueWithId,
    *const T: GetU16<U, V> + GetU16_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_5::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_tuple(v: *const TupleSharedFlag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSharedFlag>).call_shared_flag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_lazy_deopt_on_throw(v: *const TupleLazyDeoptOnThrow) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLazyDeoptOnThrow>).call_lazy_deopt_on_throw(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_switch_op_case_tuple(
    v: *const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleSwitchOpCase).call_switch_op_case(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_allocation_type_tuple(v: *const TupleAllocationType) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleAllocationType>).call_allocation_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_tuple(v: *const tuple_1_6) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_6>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_create_arguments_type_tuple(v: *const TupleCreateArgumentsType) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleCreateArgumentsType>).call_create_arguments_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_8(v: *const tuple_1_5) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_5>).call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_conversion_tuple(
    v: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleObjectConversionLazyDeoptOnThrow>).call_object_conversion(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_5<T: Copy, U: Copy, V: Copy>(v: *const T) -> usize
where
    U: HashValueWithV<V>,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_2::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_ref_tuple(
    v: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleMapRef).call_map_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_tuple(v: *const TupleCheckForNull) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleCheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_9<T: Copy, U: Copy>(v: *const T) -> usize
where
    U: HashValueWithTransition,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_6::<U>(v))
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_10<T: Copy, U: Copy>(v: *const T) -> usize
where
    *const T: GetOperation<*const U, U>,
    *const U: HashValueWithP,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_7::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_7<T: Copy, U: Copy, V: Copy>(v: *const T) -> usize
where
    *const U: FastHashCombineGrowFastElementsMode<V>,
    *const T: Get<U, V> + Get_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_3::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_tuple(v: *const TupleNameRefWeakHomomorphicFixedArrayRef) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleNameRefWeakHomomorphicFixedArrayRef>).call_name_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_trap_id_tuple(v: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_3>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_arguments_length_op_kind_tuple(v: *const TupleArgumentsLengthOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleArgumentsLengthOpKind>).call_arguments_length_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple(v: *const TupleBinOpStructType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBinOpStructType>).call_bin_op(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple_2(v: *const TupleBinOpRegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleBinOpRegisterRepresentation>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple_3(
    v: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleBinOp).call_bin_op(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_word32_pair_op_kind_tuple(
    v: *const TupleAtomicWord32PairOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleAtomicWord32PairOpKind>).call_atomic_word32_pair_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_tuple(
    v: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleBlock).call_block(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_tuple_2(v: *const tuple<*mut Block, *mut Block, BranchHint>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<*mut Block, *mut Block, BranchHint>>).call_block(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_11<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_4<T, U, V, W>>>().call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_or_deopt_op_kind_tuple(
    v: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>>)
            .call_change_or_deopt_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_comparison_op_kind_tuple(v: *const TupleComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleComparisonOpKind>).call_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_tuple(v: *const TupleUntaggedKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleUntaggedKind>).call_untagged_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_tuple(
    v: *const tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTupleJSPrimitiveKindUntaggedKind).call_js_primitive_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_convert_op_kind_tuple(v: *const TupleConvertOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleConvertOpKind>).call_convert_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_binop_op_kind_tuple(v: *const TupleFloatBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleFloatBinopOpKind>).call_float_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_unary_op_kind_tuple(v: *const TupleFloatUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleFloatUnaryOpKind>).call_float_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_binop_op_kind_tuple(v: *const TupleGenericBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleGenericBinopOpKind>).call_generic_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_unop_op_kind_tuple(v: *const TupleGenericUnopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleGenericUnopOpKind>).call_generic_unop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple(
    v: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<LoadOpKind, CppHeapPointerTagRange, i32>>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_2(v: *const TupleLoadOpKindWriteBarrierKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLoadOpKindWriteBarrierKind>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_3(v: *const TupleLoadOpKindRegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLoadOpKindRegisterRepresentation>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_4(
    v: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_5(
    v: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_new_array_op_kind_tuple(v: *const TupleNewArrayOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleNewArrayOpKind>).call_new_array_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_numeric_kind_tuple(v: *const TupleNumericKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleNumericKind>).call_numeric_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_is_op_kind_tuple(v: *const TupleObjectIsOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleObjectIsOpKind>).call_object_is_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_effects_tuple(v: *const TupleOpEffects) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleOpEffects>).call_op_effects(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_binop_op_kind_tuple(
    v: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleOverflowCheckedBinopOpKind>).call_overflow_checked_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_unary_op_kind_tuple(
    v: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleOverflowCheckedUnaryOpKind>).call_overflow_checked_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_6<T: Copy, U: Copy, V: Copy>(v: *const tuple<T, U, V>) -> usize
where
    T: FastHashCombineSimd128ReplaceLaneOpKind<U, V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, U, V>>>().call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_tuple(
    v: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(
            FastHashTuple<tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>>
        )
        .call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_tuple_2(
    v: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<RegisterRepresentation, Type, bool>>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shift_op_kind_tuple(v: *const TupleShiftOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleShiftOpKind>).call_shift_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_extract_lane_op_kind_tuple(
    v: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSimd128ExtractLaneOpKind>).call_simd128_extract_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_lane_memory_op_mode_tuple(
    v: *const TupleSimd128LaneMemoryOpMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSimd128LaneMemoryOpMode>).call_simd128_lane_memory_op_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_replace_lane_op_kind_tuple(
    v: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSimd128ReplaceLaneOpKind>).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_string_to_case_intl_op_kind_tuple(
    v: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleStringToCaseIntlOpKind>).call_string_to_case_intl_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_transition_and_store_array_element_op_kind_tuple(
    v: *const TupleTransitionAndStoreArrayElementOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleTransitionAndStoreArrayElementOpKind>)
            .call_transition_and_store_array_element_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_tuple_2(v: *const TupleUntaggedKind_2) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleUntaggedKind_2>).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind_tuple(
    v: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTupleWordBinopDeoptOnOverflowOpKind).call_word_binop_deopt_on_overflow_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_op_kind_tuple(v: *const TupleWordBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleWordBinopOpKind>).call_word_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_unary_op_kind_tuple(v: *const TupleWordUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleWordUnaryOpKind>).call_word_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_tuple(v: *const TupleValueTypeSharedFlagAtomicMemoryOrder) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder>).call_value_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_tuple_2(v: *const TupleValueTypeTrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleValueTypeTrapId>).call_value_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_u8_bool(v: u8, vs: bool, vs_2: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_10::<bool, TrustedPointerTag>(vs, vs_2),
        rt::zeroed!(fast_hash<u8>).call_u8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_bool(v: u8, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<u8>).call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_i32(v: *const u8, vs: i32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_i32_i32(vs), rt::zeroed!(fast_hash<u8>).call_u8(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_u8_u8(v: u8, vs: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_u8(vs), rt::zeroed!(fast_hash<u8>).call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8(v: u8) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u8>).call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_branch_hint(
    v: *const usize,
    vs: i32,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_block_index(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_8<
    T: Copy,
    Ts0: Copy,
    Ts1: Copy,
    U: Copy,
    V: Copy,
    Ts4: Copy,
    Ts5: Copy,
    Ts2: Copy,
    Ts3: Copy,
>(
    v: *const T,
    vs: *const Ts0,
    vs_2: *const Ts1,
    vs_3: U,
    vs_4: V,
    vs_5: Ts4,
    vs_6: Ts5,
) -> usize
where
    *const Ts0: FastHashCombineWriteBarrierKind<Ts1, U, V, Ts4, Ts5, Ts2, Ts3>,
    T: HashValueWithId,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombineWriteBarrierKind<Ts1, U, V, Ts4, Ts5, Ts2, Ts3>>::fast_hash_combine(
            vs, vs_2, vs_3, vs_4, vs_5, vs_6,
        ),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

pub trait FastHashCombineWriteBarrierKind<Ts0, T, U, Ts3, Ts4, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0, vs_2: T, vs_3: U, vs_4: Ts3, vs_5: Ts4) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_usize_usize(
    v: *const usize,
    vs: *const usize,
    vs_2: *const usize,
    vs_3: *const usize,
    vs_4: usize,
    vs_5: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_9::<usize, usize, usize, usize, Flags<CallDescriptorFlag, u32>>(
            vs, vs_2, vs_3, vs_4, vs_5,
        ),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_9<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    v: *const T,
    vs: *const Ts0,
    vs_2: *const Ts1,
    vs_3: Ts2,
    vs_4: Ts3,
) -> usize
where
    *const Ts0: FastHashCombineUsize<Ts1, Ts2, Ts3>,
    T: HashValueWithId,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombineUsize<Ts1, Ts2, Ts3>>::fast_hash_combine(vs, vs_2, vs_3, vs_4),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

pub trait FastHashCombineUsize<Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0, vs_2: Ts1, vs_3: Ts2) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_call_descriptor_flag(
    v: *const usize,
    vs: *const usize,
    vs_2: usize,
    vs_3: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_usize_usize_call_descriptor_flag(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_usize_call_descriptor_flag(
    v: *const usize,
    vs: usize,
    vs_2: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_10::<usize, Flags<CallDescriptorFlag, u32>>(vs, vs_2),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_bool(
    v: *const usize,
    vs: *const NameRef,
    vs_2: *const FeedbackSource,
    vs_3: bool,
    vs_4: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_name_ref_feedback_source(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_effect_handler(v: usize, vs: *const EffectHandler) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_4::<*const EffectHandler, FastHashEffectHandler>(vs),
        rt::zeroed!(fast_hash<usize>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_switch_op_case(v: *const usize, vs: SwitchOpCase) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_4::<SwitchOpCase, FastHashSwitchOpCase>(vs),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_call_descriptor_flag(v: Flags<CallDescriptorFlag, u32>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<Flags<CallDescriptorFlag, u32>>).call_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_maps_flags(v: *const CheckMapsFlags, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<CheckMapsFlags>).call_3(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_bool(v: *const SharedFlag, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<SharedFlag>).call_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order_optional(
    v: *const SharedFlag,
    vs: *const optional<u8>,
    vs_2: WriteBarrierKind,
    vs_3: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind::<ArraySetOpKind>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<SharedFlag>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order(
    v: *const SharedFlag,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<SharedFlag>).call_3(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_strong_alias<T: Copy>(v: *const StrongAlias<T, bool>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<StrongAlias<T, bool>>>().call_3(v))
}

pub trait FastHashCombineOpIndexBool<T, Ts1, Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_2: Ts1) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool(
    v: *const ConstVector<OpIndex>,
    vs: *const bool,
    vs_2: BytecodeOffset,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_bytecode_offset(vs, vs_2),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector<T: Copy, Ts0: Copy, U: Copy>(
    v: ConstVector<OpIndex>,
    vs: T,
) -> usize
where
    T: FastHashCombineI32<Ts0, U>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombineI32<Ts0, U>>::fast_hash_combine(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

pub trait FastHashCombineOpIndex<T, T_2, Ts0, U>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool_tuple(
    v: ConstVector<OpIndex>,
    vs: *const TupleBoolTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool_tuple_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleBool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_2::<TupleBool, bool>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple<T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_1<*const T>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_4::<T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_fast_api_call_parameters(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_fast_api_call_parameters_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_ptr<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    U: HashValueWithId,
    T: HashValueWithV<V>,
    *const Ts0: GetTsCallDescriptor<T, U> + GetTsCallDescriptor_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_ptr_tuple::<Ts0, T, U, V>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_array_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArrayType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_array_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_struct_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleStructTypeBool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_struct_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_struct_type_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleStructTypeCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_struct_type_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_struct_type_3(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleStructType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_struct_type_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_i32(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<i32, i32, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_i32_2(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<i32, RegisterRepresentation, *const i8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_5<Ts0: Copy, T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    T: FastHashCombine,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple::<Ts0, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u8<const N: usize>(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArray<array<u8, N>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_tuple::<N>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u32_tuple(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_1_5,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_2::<tuple_1_5, u32>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_usize_tuple(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleUsizeNameRef,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_usize_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_usize_tuple_2(
    v: ConstVector<OpIndex>,
    vs: *const tuple_1_4,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_usize_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u16(
    v: ConstVector<OpIndex>,
    vs: *const TupleU16RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_3::<TupleU16RegisterRepresentation, u16, RegisterRepresentation>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_shared_flag(
    v: ConstVector<OpIndex>,
    vs: *const TupleSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_lazy_deopt_on_throw(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_lazy_deopt_on_throw(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_switch_op_case(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_switch_op_case_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_allocation_type(
    v: ConstVector<OpIndex>,
    vs: *const TupleAllocationType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_allocation_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_atomic_memory_order(
    v: ConstVector<OpIndex>,
    vs: *const tuple_1_6,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_create_arguments_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleCreateArgumentsType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_create_arguments_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_6(v: ConstVector<OpIndex>, vs: *const tuple_1_5) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_8(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_object_conversion(
    v: ConstVector<OpIndex>,
    vs: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_object_conversion_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_2<Ts0: Copy, T: Copy, U: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    T: HashValueWithV<U>,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_5::<Ts0, T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_map_ref(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_map_ref_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_check_for_null(
    v: ConstVector<OpIndex>,
    vs: *const TupleCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_7<Ts0: Copy, T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    T: HashValueWithTransition,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_9::<Ts0, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_8<Ts0: Copy, T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    *const Ts0: GetOperation<*const T, T>,
    *const T: HashValueWithP,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_10::<Ts0, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_4<Ts0: Copy, T: Copy, U: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    *const T: FastHashCombineGrowFastElementsMode<U>,
    *const Ts0: Get<T, U> + Get_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_7::<Ts0, T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_name_ref(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleNameRefWeakHomomorphicFixedArrayRef,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_name_ref_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_trap_id(v: ConstVector<OpIndex>, vs: *const tuple_1_3) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_trap_id_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_arguments_length_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleArgumentsLengthOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_arguments_length_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bin_op(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleBinOpStructType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bin_op_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bin_op_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleBinOpRegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bin_op_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bin_op_3(
    v: ConstVector<OpIndex>,
    vs: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bin_op_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_atomic_word32_pair_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleAtomicWord32PairOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_word32_pair_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_2(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*mut Block, *mut Block, BranchHint>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_9<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_11::<T, U, V, W>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_change_or_deopt_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_change_or_deopt_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_comparison_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_comparison_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_untagged_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_js_primitive_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_js_primitive_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_convert_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleConvertOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_convert_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_float_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFloatBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_float_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleFloatUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_generic_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_generic_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_generic_unop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_generic_unop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleLoadOpKindWriteBarrierKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_3(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleLoadOpKindRegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_4(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleLoadOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_3::<TupleLoadOpKind, LoadOpKind, Simd128LoadPairDeinterleaveOpKind>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_5(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_4(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_6(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_5(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_new_array_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleNewArrayOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_new_array_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_numeric_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleNumericKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_numeric_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_object_is_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleObjectIsOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_object_is_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_op_effects(
    v: ConstVector<OpIndex>,
    vs: *const TupleOpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_effects_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_overflow_checked_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_overflow_checked_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_overflow_checked_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_overflow_checked_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_3<T: Copy, U: Copy, V: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const tuple<T, U, V>,
) -> usize
where
    T: FastHashCombineSimd128ReplaceLaneOpKind<U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_6::<T, U, V>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_register_representation(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_register_representation_2(
    v: ConstVector<OpIndex>,
    vs: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_shift_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shift_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_simd128_extract_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_simd128_extract_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_simd128_lane_memory_op_mode(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleSimd128LaneMemoryOpMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_simd128_lane_memory_op_mode_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_simd128_replace_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_simd128_replace_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_string_to_case_intl_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_string_to_case_intl_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_transition_and_store_array_element_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleTransitionAndStoreArrayElementOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transition_and_store_array_element_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_untagged_kind_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleUntaggedKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_binop_deopt_on_overflow_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWordBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleWordUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_value_type(
    v: ConstVector<OpIndex>,
    vs: *const TupleValueTypeSharedFlagAtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_value_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_value_type_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleValueTypeTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_value_type_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u32(v: *const ConstVector<OpIndex>, vs: u32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v::<u32>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_usize(v: ConstVector<OpIndex>, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_bool(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_2: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_bool(vs, vs_2),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_branch_hint(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_2),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

pub trait FastHashCombineOpIndexBlockIndex<T, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_2: T, vs_3: Ts2) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_block_index(
    v: *const ConstVector<OpIndex>,
    vs: *const BlockIndex,
    vs_2: *const BlockIndex,
    vs_3: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_block_index_effect_handler(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_block_index_2(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_block_index_branch_hint(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_ts_call_descriptor(
    v: *const ConstVector<OpIndex>,
    vs: *const TSCallDescriptor,
    vs_2: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_ts_call_descriptor(vs, vs_2),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_op_index(v: ConstVector<OpIndex>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_effect_handler(v: Vector<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashVector<Vector<EffectHandler>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_switch_op_case(
    v: *const Vector<SwitchOpCase>,
    vs: *mut Block,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_block(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<SwitchOpCase>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_abort_reason(v: AbortReason) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<AbortReason>).call_abort_reason(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_allocation_alignment(v: AllocationAlignment) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<AllocationAlignment>).call_allocation_alignment(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_allocation_type_allocation_alignment(
    v: AllocationType,
    vs: AllocationAlignment,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_allocation_alignment(vs),
        rt::zeroed!(fast_hash<AllocationType>).call_allocation_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_allocation_type_allocation_type(v: AllocationType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<AllocationType>).call_allocation_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order(v: AtomicMemoryOrder) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_branch_hint_select_op_implementation(
    v: BranchHint,
    vs: SelectOpImplementation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_select_op_implementation(vs),
        rt::zeroed!(fast_hash<BranchHint>).call_branch_hint(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_branch_hint_branch_hint(v: BranchHint) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<BranchHint>).call_branch_hint(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_code_entrypoint_tag(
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
        fast_hash_combine_with_v_8::<
            usize,
            usize,
            usize,
            *const usize,
            *const usize,
            usize,
            Flags<CallDescriptorFlag, u32>,
            usize,
            usize,
        >(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<usize>).call_code_entrypoint_tag(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_convert_receiver_mode(v: ConvertReceiverMode) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ConvertReceiverMode>).call_convert_receiver_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_create_arguments_type(v: *const CreateArgumentsType, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_i32(vs),
        rt::zeroed!(fast_hash<CreateArgumentsType>).call_create_arguments_type(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_elements_kind(v: ElementsKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ElementsKind>).call_elements_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_5(v: u32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u32>).call_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_cell(v: Handle<FeedbackCell>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashHandle).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_map(v: *const MaybeHandle<Map>, vs: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_map(vs), rt::zeroed!(FastHashMaybeHandle).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map(v: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashMaybeHandle).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_conversion(v: ObjectConversion, vs: *const LazyDeoptOnThrow) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<ObjectConversion>).call_object_conversion(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_root_index(v: RootIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<RootIndex>).call_root_index(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_11<T: Copy, Ts0: Copy, U: Copy>(v: *const T, vs: Ts0) -> usize
where
    Ts0: FastHashCombine,
    T: HashValueWithV<U>,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine>::fast_hash_combine(vs),
        rt::zeroed::<fast_hash<T>>().call_2::<U>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_trusted_pointer_tag(v: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u16>).call_trusted_pointer_tag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_ref(
    v: *const ZoneCompactSet<MapRef>,
    vs: *const CheckMapsFlags,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_maps_flags(vs, vs_2),
        rt::zeroed!(fast_hash<ZoneCompactSet<MapRef>>).call_2::<MapRef>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_call_descriptor_kind(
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
        fast_hash_combine_with_v_code_entrypoint_tag(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(fast_hash<CallDescriptorKind>).call_call_descriptor_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(
    v: *const CheckForMinusZeroMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<CheckForMinusZeroMode>).call_check_for_minus_zero_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_minus_zero_mode_check_for_minus_zero_mode(
    v: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<CheckForMinusZeroMode>).call_check_for_minus_zero_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_struct_set_op_kind(
    v: CheckForNull,
    vs: *const optional<u8>,
    vs_2: WriteBarrierKind,
    vs_3: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind::<StructSetOpKind>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_atomic_memory_order_optional(
    v: CheckForNull,
    vs: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_shared_flag(v: CheckForNull, vs: *const SharedFlag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<SharedFlagTag>(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_atomic_memory_order(
    v: CheckForNull,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_6<T: Copy>(v: *const T) -> usize
where
    T: HashValueWithTransition,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_6(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_source_bool(
    v: *const FeedbackSource,
    vs: bool,
    vs_2: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_lazy_deopt_on_throw(vs, vs_2),
        rt::zeroed!(fast_hash<FeedbackSource>).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_source_check_for_minus_zero_mode(
    v: *const FeedbackSource,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_check_for_minus_zero_mode(vs),
        rt::zeroed!(fast_hash<FeedbackSource>).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_2<T: Copy>(v: *const T) -> usize
where
    *const T: HashValueWithP,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_4(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_grow_fast_elements_mode(
    v: *const GrowFastElementsMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<GrowFastElementsMode>).call_grow_fast_elements_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_access_kind(v: MemoryAccessKind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation(vs),
        rt::zeroed!(fast_hash<MemoryAccessKind>).call_memory_access_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_feedback_source(
    v: *const NameRef,
    vs: *const FeedbackSource,
    vs_2: bool,
    vs_3: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_feedback_source_bool(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<NameRef>).call_5(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_weak_homomorphic_fixed_array_ref(
    v: *const NameRef,
    vs: *const WeakHomomorphicFixedArrayRef,
    vs_2: *const i32,
    vs_3: *const bool,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_weak_homomorphic_fixed_array_ref(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<NameRef>).call_5(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_stack_check_kind(v: StackCheckKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StackCheckKind>).call_stack_check_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_trap_id(v: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_weak_homomorphic_fixed_array_ref(
    v: *const WeakHomomorphicFixedArrayRef,
    vs: *const i32,
    vs_2: *const bool,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_bool_feedback_source(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<WeakHomomorphicFixedArrayRef>).call_5(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_write_barrier_kind_atomic_memory_order(
    v: *const WriteBarrierKind,
    vs: *const optional<u8>,
    vs_2: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_i32(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_write_barrier_kind<Ts0: Copy>(v: WriteBarrierKind, vs: Ts0) -> usize
where
    Ts0: FastHashCombineArraySetOpKind,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombineArraySetOpKind>::fast_hash_combine(vs),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_arguments_length_op_kind(v: *const ArgumentsLengthOpKind, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_i32(vs),
        rt::zeroed!(fast_hash<ArgumentsLengthOpKind>).call_arguments_length_op_kind(*v),
    )
}

pub trait FastHashCombineArraySetOpKind: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_array_set_op_kind(v: ArraySetOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ArraySetOpKind>).call_array_set_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_struct_type(
    v: *const AtomicRMWOpBinOp,
    vs: *const *const StructType,
    vs_2: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null::<
            *const StructType,
            *const ModuleTypeIndex,
            i32,
            AtomicMemoryOrder,
            ModuleTypeIndex,
            AtomicMemoryOrder,
            StructType,
        >(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_register_representation(
    v: AtomicRMWOpBinOp,
    vs: RegisterRepresentation,
    vs_2: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_memory_representation(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_value_type(
    v: AtomicRMWOpBinOp,
    vs: ValueType,
    vs_2: *const SharedFlag,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_value_type_atomic_memory_order(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_word32_pair_op_kind(v: *const AtomicWord32PairOpKind, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_i32(vs),
        rt::zeroed!(fast_hash<AtomicWord32PairOpKind>).call_atomic_word32_pair_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bigint_binop_op_kind(v: BigIntBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntBinopOpKind>).call_bigint_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bigint_comparison_op_kind(v: BigIntComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntComparisonOpKind>).call_bigint_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bigint_unary_op_kind(v: BigIntUnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<BigIntUnaryOpKind>).call_bigint_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_block(v: *mut Block, vs: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_branch_hint_branch_hint(vs),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_effect_handler(
    v: *const *mut Block,
    vs: *const *mut Block,
    vs_2: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_11::<*mut Block, Vector<EffectHandler>, Block>(vs, vs_2),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_branch_hint(
    v: *const *mut Block,
    vs: *mut Block,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_block(vs, vs_2),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_bool(v: BlockIndex, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(FastHashBlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_usize(v: BlockIndex, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(FastHashBlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_effect_handler(
    v: *const BlockIndex,
    vs: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_effect_handler(vs), rt::zeroed!(FastHashBlockIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_branch_hint(v: BlockIndex, vs: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_branch_hint_branch_hint(vs),
        rt::zeroed!(FastHashBlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_block_index_effect_handler(
    v: *const BlockIndex,
    vs: *const BlockIndex,
    vs_2: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_effect_handler(vs, vs_2),
        rt::zeroed!(FastHashBlockIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_block_index_branch_hint(
    v: BlockIndex,
    vs: BlockIndex,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_2),
        rt::zeroed!(FastHashBlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_op_assumption(
    v: ChangeOpAssumption,
    vs: RegisterRepresentation,
    vs_2: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation::<RegisterRepresentation>(vs, vs_2),
        rt::zeroed!(fast_hash<ChangeOpAssumption>).call_change_op_assumption(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_op_kind(
    v: ChangeOpKind,
    vs: ChangeOpAssumption,
    vs_2: RegisterRepresentation,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_change_op_assumption(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ChangeOpKind>).call_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_or_deopt_op_kind(
    v: *const ChangeOrDeoptOpKind,
    vs: *const CheckForMinusZeroMode,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<ChangeOrDeoptOpKind>).call_change_or_deopt_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_comparison_op_kind(v: ComparisonOpKind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation(vs),
        rt::zeroed!(fast_hash<ComparisonOpKind>).call_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_assumptions(v: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_input_assumptions(
    v: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    vs: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_assumptions(vs),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOpUntaggedKind>).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_feedback_source(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_untagged_kind(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    vs: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs_2: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_check_for_minus_zero_mode(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_check_for_minus_zero_mode(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs: *const CheckForMinusZeroMode,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind>).call_untagged_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_convert_op_kind_convert_op_kind(v: ConvertOpKind, vs: ConvertOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_convert_op_kind(vs),
        rt::zeroed!(fast_hash<ConvertOpKind>).call_convert_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_convert_op_kind(v: ConvertOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<ConvertOpKind>).call_convert_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_interpretation_check_for_minus_zero_mode(
    v: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_check_for_minus_zero_mode(vs),
        rt::zeroed!(fast_hash<ConvertUntaggedToJSPrimitiveOpInputInterpretation>).call_input_interpretation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_register_representation(
    v: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    vs: RegisterRepresentation,
    vs_2: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_input_interpretation_check_for_minus_zero_mode(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>).call_js_primitive_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_interpretation_feedback_source(
    v: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<ConvertWordToSmiOrDeoptOpInputInterpretation>).call_input_interpretation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_double_array_min_max_op_kind(v: DoubleArrayMinMaxOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<DoubleArrayMinMaxOpKind>).call_double_array_min_max_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_4<T: Copy, U: Copy>(v: T) -> usize
where
    U: Call<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), <U as Call<T>>::call(&mut rt::zeroed::<U>(), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_find_ordered_hash_entry_op_kind(v: FindOrderedHashEntryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<FindOrderedHashEntryOpKind>).call_find_ordered_hash_entry_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_binop_op_kind(v: FloatBinopOpKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_representation_float_representation(vs),
        rt::zeroed!(fast_hash<FloatBinopOpKind>).call_float_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_representation_word_representation(
    v: FloatRepresentation,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<FloatRepresentation>).call_float_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_representation_float_representation(v: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<FloatRepresentation>).call_float_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_unary_op_kind(v: FloatUnaryOpKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_representation_float_representation(vs),
        rt::zeroed!(fast_hash<FloatUnaryOpKind>).call_float_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_frame_constant_op_kind(v: FrameConstantOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<FrameConstantOpKind>).call_frame_constant_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_binop_op_kind(
    v: GenericBinopOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<GenericBinopOpKind>).call_generic_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_unop_op_kind(
    v: GenericUnopOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<GenericUnopOpKind>).call_generic_unop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_stack_check_op_kind(v: JSStackCheckOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<JSStackCheckOpKind>).call_js_stack_check_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_trusted_pointer_tag_range(
    v: *const LoadOpKind,
    vs: *const CppHeapPointerTagRange,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_11::<CppHeapPointerTagRange, i32, CppHeapPointerTagRange>(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_memory_representation(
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
        fast_hash_combine_with_v_8::<
            MemoryRepresentation,
            WriteBarrierKind,
            optional<u8>,
            i32,
            u8,
            bool,
            TrustedPointerTag,
            i32,
            u8,
        >(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_lane_kind(
    v: *const LoadOpKind,
    vs: *const LaneKind,
    vs_2: *const u8,
    vs_3: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_lane_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_transform_kind(
    v: *const LoadOpKind,
    vs: *const Simd128LoadTransformOpTransformKind,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transform_kind(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_transform_kind_2(
    v: *const LoadOpKind,
    vs: *const Simd256LoadTransformOpTransformKind,
    vs_2: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transform_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_representation_memory_access_kind(
    v: MemoryRepresentation,
    vs: MemoryAccessKind,
    vs_2: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_memory_access_kind(vs, vs_2),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_representation_register_representation(
    v: *const MemoryRepresentation,
    vs: *const RegisterRepresentation,
    vs_2: i32,
    vs_3: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_i32(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_new_array_op_kind(v: NewArrayOpKind, vs: AllocationType) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_allocation_type_allocation_type(vs),
        rt::zeroed!(fast_hash<NewArrayOpKind>).call_new_array_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_numeric_kind(v: NumericKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_representation_float_representation(vs),
        rt::zeroed!(fast_hash<NumericKind>).call_numeric_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_assumptions_2(v: ObjectIsOpInputAssumptions) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<ObjectIsOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_is_op_kind(v: ObjectIsOpKind, vs: ObjectIsOpInputAssumptions) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_assumptions_2(vs),
        rt::zeroed!(fast_hash<ObjectIsOpKind>).call_object_is_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_effects(v: OpEffects, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<OpEffects>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_i32(
    v: *const OpIndex,
    vs: i32,
    vs_2: ModuleTypeIndex,
    vs_3: u8,
    vs_4: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_module_type_index(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(FastHashOpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_op_index(v: OpIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashOpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_op_index<T: Copy, U: Copy, Ts2: Copy, Ts1: Copy>(
    v: *const Opcode,
    vs: T,
    vs_2: U,
    vs_3: Ts2,
) -> usize
where
    T: FastHashCombineOpIndexBool<U, Ts2, Ts1>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombineOpIndexBool<U, Ts2, Ts1>>::fast_hash_combine(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_2<T: Copy, U: Copy, Ts0: Copy, Ts1: Copy, V: Copy>(
    v: *const Opcode,
    vs: T,
    vs_2: U,
) -> usize
where
    T: FastHashCombineOpIndex<U, Ts0, Ts1, V>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombineOpIndex<U, Ts0, Ts1, V>>::fast_hash_combine(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bool(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBoolTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bool_tuple(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bool_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bool_tuple_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_ptr<Ts1: Copy, T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    U: HashValueWithId,
    T: HashValueWithV<V>,
    *const Ts1: GetTsCallDescriptor<T, U> + GetTsCallDescriptor_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_ptr::<Ts1, T, U, V>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_5<Ts1: Copy, T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    T: FastHashCombine,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_5::<Ts1, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_u32(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const tuple_1_5,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_u32_tuple(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_usize_tuple(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_4,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_usize_tuple_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_u16(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleU16RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_u16(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_shared_flag(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_shared_flag(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_lazy_deopt_on_throw(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_lazy_deopt_on_throw(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_allocation_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleAllocationType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_allocation_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_atomic_memory_order(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_6,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_6(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_5,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_6(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_object_conversion(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleObjectConversionLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_object_conversion(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple<Ts1: Copy, T: Copy, U: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    T: HashValueWithV<U>,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_2::<Ts1, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_check_for_null(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_check_for_null(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_7<Ts1: Copy, T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    T: HashValueWithTransition,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_7::<Ts1, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_2<Ts1: Copy, T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    *const Ts1: GetOperation<*const T, T>,
    *const T: HashValueWithP,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_8::<Ts1, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_4<Ts1: Copy, T: Copy, U: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    *const T: FastHashCombineGrowFastElementsMode<U>,
    *const Ts1: Get<T, U> + Get_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_4::<Ts1, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_trap_id(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_1_3,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_trap_id(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bin_op(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleBinOpRegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bin_op_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bin_op_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bin_op_3(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_8<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombineChangeOpKind<U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_9::<T, U, V, W>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_comparison_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleComparisonOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_comparison_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_untagged_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_untagged_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_convert_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleConvertOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_convert_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_float_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFloatBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_float_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_float_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleFloatUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_float_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_generic_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_generic_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_generic_unop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_generic_unop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_new_array_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleNewArrayOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_new_array_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_numeric_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleNumericKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_numeric_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_object_is_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleObjectIsOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_object_is_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_op_effects(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleOpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_op_effects(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_overflow_checked_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleOverflowCheckedBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_overflow_checked_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_overflow_checked_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleOverflowCheckedUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_overflow_checked_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_3<T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<T, U, V>,
) -> usize
where
    T: FastHashCombineSimd128ReplaceLaneOpKind<U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_3::<T, U, V>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_register_representation(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const tuple<RegisterRepresentation, Type, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_register_representation_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_shift_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleShiftOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_shift_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_simd128_extract_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ExtractLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_simd128_extract_lane_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_simd128_replace_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleSimd128ReplaceLaneOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_simd128_replace_lane_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_string_to_case_intl_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_string_to_case_intl_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_untagged_kind_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleUntaggedKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_untagged_kind_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_word_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWordBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_word_binop_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_word_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleWordUnaryOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_word_unary_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_value_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleValueTypeSharedFlagAtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_value_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_value_type_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_2: *const TupleValueTypeTrapId,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_value_type_2(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_usize(v: *const Opcode, vs: ConstVector<OpIndex>, vs_2: usize) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_usize(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_opcode<T: Copy, U: Copy, Ts3: Copy>(
    v: *const Opcode,
    vs: T,
    vs_2: U,
    vs_3: U,
    vs_4: Ts3,
) -> usize
where
    T: FastHashCombineOpIndexBlockIndex<U, Ts3>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombineOpIndexBlockIndex<U, Ts3>>::fast_hash_combine(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode(v: *const Opcode, vs: ConstVector<OpIndex>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_op_index(vs),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_binop_op_kind(
    v: OverflowCheckedBinopOpKind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<OverflowCheckedBinopOpKind>).call_overflow_checked_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_unary_op_kind(
    v: OverflowCheckedUnaryOpKind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<OverflowCheckedUnaryOpKind>).call_overflow_checked_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_str(
    v: *const RegisterRepresentation,
    vs: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_3::<*const i8, i8>(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_i32(
    v: *const RegisterRepresentation,
    vs: i32,
    vs_2: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_u8(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_lazy_deopt_on_throw(
    v: RegisterRepresentation,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_branch_hint(
    v: RegisterRepresentation,
    vs: BranchHint,
    vs_2: SelectOpImplementation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_branch_hint_select_op_implementation(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_input_interpretation_check_for_minus_zero_mode(
    v: RegisterRepresentation,
    vs: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_2: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_interpretation_check_for_minus_zero_mode(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_input_interpretation_feedback_source(
    v: *const RegisterRepresentation,
    vs: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs_2: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_interpretation_feedback_source(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_memory_representation(
    v: RegisterRepresentation,
    vs: MemoryRepresentation,
    vs_2: MemoryAccessKind,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_memory_representation_memory_access_kind(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_register_representation_tagged_bitcast_op_kind(
    v: RegisterRepresentation,
    vs: RegisterRepresentation,
    vs_2: TaggedBitcastOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation::<TaggedBitcastOpKind>(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation<Ts0: Copy>(v: RegisterRepresentation, vs: Ts0) -> usize
where
    Ts0: FastHashCombine,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine>::fast_hash_combine(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_type(
    v: RegisterRepresentation,
    vs: *const Type,
    vs_2: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_type(vs, vs_2),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_register_representation(
    v: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_same_value_op_mode(v: SameValueOpMode) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<SameValueOpMode>).call_same_value_op_mode(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_select_op_implementation(v: SelectOpImplementation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<SelectOpImplementation>).call_select_op_implementation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shift_op_kind(v: ShiftOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<ShiftOpKind>).call_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_binop_op_kind(v: Simd128BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128BinopOpKind>).call_simd128_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_extract_lane_op_kind(v: Simd128ExtractLaneOpKind, vs: u8) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8(vs),
        rt::zeroed!(fast_hash<Simd128ExtractLaneOpKind>).call_simd128_extract_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_lane_kind(v: *const LaneKind, vs: *const u8, vs_2: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_i32(vs, vs_2),
        rt::zeroed!(fast_hash<LaneKind>).call_lane_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_lane_memory_op_mode(
    v: *const Simd128LaneMemoryOpMode,
    vs: *const LoadOpKind,
    vs_2: *const LaneKind,
    vs_3: *const u8,
    vs_4: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_lane_kind(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Simd128LaneMemoryOpMode>).call_simd128_lane_memory_op_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_load_pair_deinterleave_op_kind(
    v: Simd128LoadPairDeinterleaveOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128LoadPairDeinterleaveOpKind>).call_simd128_load_pair_deinterleave_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_transform_kind(v: *const Simd128LoadTransformOpTransformKind, vs: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_i32(vs),
        rt::zeroed!(fast_hash<Simd128LoadTransformOpTransformKind>).call_transform_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_reduce_op_kind(v: Simd128ReduceOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128ReduceOpKind>).call_simd128_reduce_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_replace_lane_op_kind_u8(
    v: Simd128ReplaceLaneOpKind,
    vs: u8,
    vs_2: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_u8_u8(vs, vs_2),
        rt::zeroed!(fast_hash<Simd128ReplaceLaneOpKind>).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_replace_lane_op_kind_simd128_replace_lane_op_kind(
    v: Simd128ReplaceLaneOpKind,
    vs: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8(vs),
        rt::zeroed!(fast_hash<Simd128ReplaceLaneOpKind>).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_shift_op_kind(v: Simd128ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128ShiftOpKind>).call_simd128_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_shuffle_op_kind(
    v: *const Simd128ShuffleOpKind,
    vs: *const array<u8, 16>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_array::<16>(vs),
        rt::zeroed!(fast_hash<Simd128ShuffleOpKind>).call_simd128_shuffle_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_splat_op_kind(v: Simd128SplatOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128SplatOpKind>).call_simd128_splat_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_ternary_op_kind(v: Simd128TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128TernaryOpKind>).call_simd128_ternary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_test_op_kind(v: Simd128TestOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128TestOpKind>).call_simd128_test_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_unary_op_kind(v: Simd128UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd128UnaryOpKind>).call_simd128_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_binop_op_kind(v: Simd256BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256BinopOpKind>).call_simd256_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_transform_kind_2(
    v: *const Simd256LoadTransformOpTransformKind,
    vs: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_i32(vs),
        rt::zeroed!(fast_hash<Simd256LoadTransformOpTransformKind>).call_transform_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_shift_op_kind(v: Simd256ShiftOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256ShiftOpKind>).call_simd256_shift_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_splat_op_kind(v: Simd256SplatOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256SplatOpKind>).call_simd256_splat_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_ternary_op_kind(v: Simd256TernaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256TernaryOpKind>).call_simd256_ternary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_unary_op_kind(v: Simd256UnaryOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256UnaryOpKind>).call_simd256_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd256_unpack_op_kind(v: Simd256UnpackOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Simd256UnpackOpKind>).call_simd256_unpack_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_string_at_op_kind(v: StringAtOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StringAtOpKind>).call_string_at_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_string_comparison_op_kind(v: StringComparisonOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<StringComparisonOpKind>).call_string_comparison_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_string_to_case_intl_op_kind(
    v: StringToCaseIntlOpKind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<StringToCaseIntlOpKind>).call_string_to_case_intl_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_set_op_kind(v: StructSetOpKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<StructSetOpKind>).call_struct_set_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_ts_call_descriptor(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v::<OpEffects>(vs),
        FastHashTSCallDescriptor::call(&mut rt::zeroed!(FastHashTSCallDescriptor), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tagged_bitcast_op_kind(v: TaggedBitcastOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<TaggedBitcastOpKind>).call_tagged_bitcast_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_transition_and_store_array_element_op_kind(
    v: *const TransitionAndStoreArrayElementOpKind,
    vs: *const MaybeHandle<Map>,
    vs_2: MaybeHandle<Map>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_map_map(vs, vs_2),
        rt::zeroed!(fast_hash<TransitionAndStoreArrayElementOpKind>)
            .call_transition_and_store_array_element_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_assumptions_3(
    v: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<TruncateJSPrimitiveToUntaggedOpInputAssumptions>).call_input_assumptions(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_input_assumptions_2(
    v: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    vs: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_assumptions_3(vs),
        rt::zeroed!(fast_hash<TruncateJSPrimitiveToUntaggedOpUntaggedKind>).call_untagged_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_try_change_op_kind(
    v: TryChangeOpKind,
    vs: FloatRepresentation,
    vs_2: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_representation_word_representation(vs, vs_2),
        rt::zeroed!(fast_hash<TryChangeOpKind>).call_try_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_type(v: *const Type, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(FastHashType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word32(v: V<Word32>, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<V<Word32>>).call_word32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word32_pair_binop_op_kind(v: Word32PairBinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word32PairBinopOpKind>).call_word32_pair_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word64_add_sub128_binop_op_kind(v: Word64AddSub128BinopOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word64AddSub128BinopOpKind>).call_word64_add_sub128_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word64_mul_wide_op_kind(v: Word64MulWideOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<Word64MulWideOpKind>).call_word64_mul_wide_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind(
    v: *const WordBinopDeoptOnOverflowOpKind,
    vs: *const WordRepresentation,
    vs_2: *const FeedbackSource,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_feedback_source(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<WordBinopDeoptOnOverflowOpKind>).call_word_binop_deopt_on_overflow_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_op_kind(v: WordBinopOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<WordBinopOpKind>).call_word_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_representation_feedback_source(
    v: *const WordRepresentation,
    vs: *const FeedbackSource,
    vs_2: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_feedback_source_check_for_minus_zero_mode(vs, vs_2),
        rt::zeroed!(fast_hash<WordRepresentation>).call_word_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_representation_word_representation(v: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(fast_hash<WordRepresentation>).call_word_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_unary_op_kind(v: WordUnaryOpKind, vs: WordRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_word_representation(vs),
        rt::zeroed!(fast_hash<WordUnaryOpKind>).call_word_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_module_type_index_i32(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_2: CheckForNull,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_check_for_null(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_module_type_index_u8(v: ModuleTypeIndex, vs: u8, vs_2: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_bool(vs, vs_2),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_atomic_memory_order_optional(
    v: ValueType,
    vs: *const SharedFlag,
    vs_2: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order_optional(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_atomic_memory_order(
    v: ValueType,
    vs: *const SharedFlag,
    vs_2: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_value_type(v: ValueType, vs: TrapId) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_trap_id(vs),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *mut Self, v: T) -> usize;
}

rt::forward!(bool as FastHashCombineBool<CheckForNull, *const optional<u8>, optional<u8>>: fast_hash_combine(v: Self, vs: CheckForNull, vs_2: *const optional<u8>) -> usize = fast_hash_combine_with_v_bool_check_for_null);

impl<U: Copy, Ts1: Copy, V: Copy, T: Copy, Ts0: Copy, Ts3: Copy, W: Copy>
    FastHashCombineStructType<U, Ts1, CheckForNull, V, T, Ts0, Ts1, Ts3, W> for *const T
where
    U: FastHashCombineI32I32<Ts1, CheckForNull, V, Ts0, Ts3>,
    T: HashValueWithV<W>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: U, vs_2: Ts1, vs_3: CheckForNull, vs_4: V) -> usize {
        fast_hash_combine_with_v_check_for_null::<T, U, Ts1, V, Ts0, Ts3, W>(v, vs, vs_2, vs_3, vs_4)
    }
}

impl<Ts0: Copy, Ts1: Copy, T: Copy, Ts2: Copy> FastHashCombineI32I32<Ts0, Ts1, T, i32, Ts2> for i32
where
    Ts0: FastHashCombineBool<Ts1, T, Ts2>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_2: Ts1, vs_3: T) -> usize {
        fast_hash_combine_with_v_i32::<Ts0, Ts1, T, Ts2>(v, vs, vs_2, vs_3)
    }
}

rt::forward!(i32 as FastHashCombineStructType<CheckForNull, *const optional<u8>, WriteBarrierKind, StructSetOpKind, i32, CheckForNull, optional<u8>, StructSetOpKind, ()>: fast_hash_combine(v: Self, vs: CheckForNull, vs_2: *const optional<u8>, vs_3: WriteBarrierKind, vs_4: StructSetOpKind) -> usize = fast_hash_combine_with_v_i32_check_for_null_optional);
rt::forward!(i32 as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_i32_i32);
rt::forward!(tuple_0 as FastHashCombineI32<tuple_0, ()>: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_tuple_12);

impl<T: Copy, U: Copy> FastHashCombineI32<T, U> for *const T
where
    U: FastHashCombine,
    Self: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple::<T, U>(v) }
}

rt::forward!(u8 as FastHashCombineBool<bool, TrustedPointerTag, TrustedPointerTag>: fast_hash_combine(v: Self, vs: bool, vs_2: TrustedPointerTag) -> usize = fast_hash_combine_with_v_u8_u8_bool);
rt::forward!(u8 as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_u8);
rt::forward!(*const usize as FastHashCombineWriteBarrierKind<usize, *const usize, *const usize, usize, Flags<CallDescriptorFlag, u32>, usize, usize>: fast_hash_combine(v: Self, vs: Self, vs_2: Self, vs_3: Self, vs_4: usize, vs_5: Flags<CallDescriptorFlag, u32>) -> usize = fast_hash_combine_with_v_usize_usize_usize);
rt::forward!(*const usize as FastHashCombineUsize<usize, usize, Flags<CallDescriptorFlag, u32>>: fast_hash_combine(v: Self, vs: Self, vs_2: usize, vs_3: Flags<CallDescriptorFlag, u32>) -> usize = fast_hash_combine_with_v_usize_call_descriptor_flag);
rt::forward!(Flags<CallDescriptorFlag, u32> as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_call_descriptor_flag);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndexBool<*const bool, BytecodeOffset, bool>: fast_hash_combine(v: Self, vs: *const bool, vs_2: BytecodeOffset) -> usize = fast_hash_combine_with_v_op_index_vector_bool);

impl<T: Copy, Ts0: Copy, U: Copy> FastHashCombineOpIndex<T, ConstVector<OpIndex>, Ts0, U> for ConstVector<OpIndex>
where
    T: FastHashCombineI32<Ts0, U>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize {
        fast_hash_combine_with_v_op_index_vector::<T, Ts0, U>(v, vs)
    }
}

impl<T: Copy> FastHashCombineOpIndex<*const tuple_1<*const T>, ConstVector<OpIndex>, tuple_1<*const T>, ()>
    for *const ConstVector<OpIndex>
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const tuple_1<*const T>) -> usize {
        fast_hash_combine_with_v_op_index_vector_tuple::<T>(v, vs)
    }
}

rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>, ConstVector<OpIndex>, tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>, ()>: fast_hash_combine(v: Self, vs: *const tuple<*const FastApiCallParameters, RegisterRepresentation, LazyDeoptOnThrow>) -> usize = fast_hash_combine_with_v_op_index_vector_fast_api_call_parameters);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleArrayType, ConstVector<OpIndex>, TupleArrayType, ()>: fast_hash_combine(v: Self, vs: *const TupleArrayType) -> usize = fast_hash_combine_with_v_op_index_vector_array_type);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleStructTypeBool, ConstVector<OpIndex>, TupleStructTypeBool, ()>: fast_hash_combine(v: Self, vs: *const TupleStructTypeBool) -> usize = fast_hash_combine_with_v_op_index_vector_struct_type);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleStructTypeCheckForNull, ConstVector<OpIndex>, TupleStructTypeCheckForNull, ()>: fast_hash_combine(v: Self, vs: *const TupleStructTypeCheckForNull) -> usize = fast_hash_combine_with_v_op_index_vector_struct_type_2);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleStructType, ConstVector<OpIndex>, TupleStructType, ()>: fast_hash_combine(v: Self, vs: *const TupleStructType) -> usize = fast_hash_combine_with_v_op_index_vector_struct_type_3);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<i32, i32, bool>, ConstVector<OpIndex>, tuple<i32, i32, bool>, ()>: fast_hash_combine(v: Self, vs: *const tuple<i32, i32, bool>) -> usize = fast_hash_combine_with_v_op_index_vector_i32);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<i32, RegisterRepresentation, *const i8>, ConstVector<OpIndex>, tuple<i32, RegisterRepresentation, *const i8>, ()>: fast_hash_combine(v: Self, vs: *const tuple<i32, RegisterRepresentation, *const i8>) -> usize = fast_hash_combine_with_v_op_index_vector_i32_2);

impl<const N: usize>
    FastHashCombineOpIndex<*const TupleArray<array<u8, N>>, ConstVector<OpIndex>, TupleArray<array<u8, N>>, ()>
    for *const ConstVector<OpIndex>
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const TupleArray<array<u8, N>>) -> usize {
        fast_hash_combine_with_v_op_index_vector_u8::<N>(v, vs)
    }
}

rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleUsizeNameRef, ConstVector<OpIndex>, TupleUsizeNameRef, ()>: fast_hash_combine(v: Self, vs: *const TupleUsizeNameRef) -> usize = fast_hash_combine_with_v_op_index_vector_usize_tuple);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>, ConstVector<OpIndex>, tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>, ()>: fast_hash_combine(v: Self, vs: *const tuple<Vector<SwitchOpCase>, *mut Block, BranchHint>) -> usize = fast_hash_combine_with_v_op_index_vector_switch_op_case);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleCreateArgumentsType, ConstVector<OpIndex>, TupleCreateArgumentsType, ()>: fast_hash_combine(v: Self, vs: *const TupleCreateArgumentsType) -> usize = fast_hash_combine_with_v_op_index_vector_create_arguments_type);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>, ConstVector<OpIndex>, tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>, ()>: fast_hash_combine(v: Self, vs: *const tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>) -> usize = fast_hash_combine_with_v_op_index_vector_map_ref);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleNameRefWeakHomomorphicFixedArrayRef, ConstVector<OpIndex>, TupleNameRefWeakHomomorphicFixedArrayRef, ()>: fast_hash_combine(v: Self, vs: *const TupleNameRefWeakHomomorphicFixedArrayRef) -> usize = fast_hash_combine_with_v_op_index_vector_name_ref);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleArgumentsLengthOpKind, ConstVector<OpIndex>, TupleArgumentsLengthOpKind, ()>: fast_hash_combine(v: Self, vs: *const TupleArgumentsLengthOpKind) -> usize = fast_hash_combine_with_v_op_index_vector_arguments_length_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleBinOpStructType, ConstVector<OpIndex>, TupleBinOpStructType, ()>: fast_hash_combine(v: Self, vs: *const TupleBinOpStructType) -> usize = fast_hash_combine_with_v_op_index_vector_bin_op);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleAtomicWord32PairOpKind, ConstVector<OpIndex>, TupleAtomicWord32PairOpKind, ()>: fast_hash_combine(v: Self, vs: *const TupleAtomicWord32PairOpKind) -> usize = fast_hash_combine_with_v_op_index_vector_atomic_word32_pair_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<*mut Block, *mut Block, Vector<EffectHandler>>, ConstVector<OpIndex>, tuple<*mut Block, *mut Block, Vector<EffectHandler>>, ()>: fast_hash_combine(v: Self, vs: *const tuple<*mut Block, *mut Block, Vector<EffectHandler>>) -> usize = fast_hash_combine_with_v_op_index_vector_block);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<*mut Block, *mut Block, BranchHint>, ConstVector<OpIndex>, tuple<*mut Block, *mut Block, BranchHint>, ()>: fast_hash_combine(v: Self, vs: *const tuple<*mut Block, *mut Block, BranchHint>) -> usize = fast_hash_combine_with_v_op_index_vector_block_2);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>, ConstVector<OpIndex>, tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>, ()>: fast_hash_combine(v: Self, vs: *const tuple<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>) -> usize = fast_hash_combine_with_v_op_index_vector_change_or_deopt_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple_4<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>, ConstVector<OpIndex>, tuple_4<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>, ()>: fast_hash_combine(v: Self, vs: *const tuple_4<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>) -> usize = fast_hash_combine_with_v_op_index_vector_js_primitive_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<LoadOpKind, CppHeapPointerTagRange, i32>, ConstVector<OpIndex>, tuple<LoadOpKind, CppHeapPointerTagRange, i32>, ()>: fast_hash_combine(v: Self, vs: *const tuple<LoadOpKind, CppHeapPointerTagRange, i32>) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleLoadOpKindWriteBarrierKind, ConstVector<OpIndex>, TupleLoadOpKindWriteBarrierKind, ()>: fast_hash_combine(v: Self, vs: *const TupleLoadOpKindWriteBarrierKind) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind_2);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleLoadOpKindRegisterRepresentation, ConstVector<OpIndex>, TupleLoadOpKindRegisterRepresentation, ()>: fast_hash_combine(v: Self, vs: *const TupleLoadOpKindRegisterRepresentation) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind_3);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleLoadOpKind, ConstVector<OpIndex>, TupleLoadOpKind, ()>: fast_hash_combine(v: Self, vs: *const TupleLoadOpKind) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind_4);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>, ConstVector<OpIndex>, tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>, ()>: fast_hash_combine(v: Self, vs: *const tuple<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind_5);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>, ConstVector<OpIndex>, tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>, ()>: fast_hash_combine(v: Self, vs: *const tuple<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>) -> usize = fast_hash_combine_with_v_op_index_vector_load_op_kind_6);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>, ConstVector<OpIndex>, tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>, ()>: fast_hash_combine(v: Self, vs: *const tuple<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>) -> usize = fast_hash_combine_with_v_op_index_vector_register_representation);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleSimd128LaneMemoryOpMode, ConstVector<OpIndex>, TupleSimd128LaneMemoryOpMode, ()>: fast_hash_combine(v: Self, vs: *const TupleSimd128LaneMemoryOpMode) -> usize = fast_hash_combine_with_v_op_index_vector_simd128_lane_memory_op_mode);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const TupleTransitionAndStoreArrayElementOpKind, ConstVector<OpIndex>, TupleTransitionAndStoreArrayElementOpKind, ()>: fast_hash_combine(v: Self, vs: *const TupleTransitionAndStoreArrayElementOpKind) -> usize = fast_hash_combine_with_v_op_index_vector_transition_and_store_array_element_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<*const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>, ConstVector<OpIndex>, tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>, ()>: fast_hash_combine(v: Self, vs: *const tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>) -> usize = fast_hash_combine_with_v_op_index_vector_word_binop_deopt_on_overflow_op_kind);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndex<u32, ConstVector<OpIndex>, u32, ()>: fast_hash_combine(v: Self, vs: u32) -> usize = fast_hash_combine_with_v_op_index_vector_u32);
rt::forward!(ConstVector<OpIndex> as FastHashCombineOpIndexBool<BlockIndex, bool, BlockIndex>: fast_hash_combine(v: Self, vs: BlockIndex, vs_2: bool) -> usize = fast_hash_combine_with_v_op_index_vector_block_index_bool);
rt::forward!(ConstVector<OpIndex> as FastHashCombineOpIndexBool<BlockIndex, BranchHint, BlockIndex>: fast_hash_combine(v: Self, vs: BlockIndex, vs_2: BranchHint) -> usize = fast_hash_combine_with_v_op_index_vector_block_index_branch_hint);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndexBlockIndex<*const BlockIndex, Vector<EffectHandler>>: fast_hash_combine(v: Self, vs: *const BlockIndex, vs_2: *const BlockIndex, vs_3: Vector<EffectHandler>) -> usize = fast_hash_combine_with_v_op_index_vector_block_index_block_index);
rt::forward!(ConstVector<OpIndex> as FastHashCombineOpIndexBlockIndex<BlockIndex, BranchHint>: fast_hash_combine(v: Self, vs: BlockIndex, vs_2: BlockIndex, vs_3: BranchHint) -> usize = fast_hash_combine_with_v_op_index_vector_block_index_block_index_2);
rt::forward!(*const ConstVector<OpIndex> as FastHashCombineOpIndexBool<*const TSCallDescriptor, OpEffects, TSCallDescriptor>: fast_hash_combine(v: Self, vs: *const TSCallDescriptor, vs_2: OpEffects) -> usize = fast_hash_combine_with_v_op_index_vector_ts_call_descriptor);
rt::forward!(Vector<EffectHandler> as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_effect_handler);
rt::forward!(AbortReason as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_abort_reason);
rt::forward!(ConvertReceiverMode as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_convert_receiver_mode);
rt::forward!(ElementsKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_elements_kind);
rt::forward!(Handle<FeedbackCell> as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_feedback_cell);
rt::forward!(RootIndex as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_root_index);
rt::forward!(TrustedPointerTag as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_trusted_pointer_tag);
rt::forward!(*const GrowFastElementsMode as FastHashCombineGrowFastElementsMode<FeedbackSource>: fast_hash_combine(v: Self, vs: *const FeedbackSource) -> usize = fast_hash_combine_with_v_grow_fast_elements_mode);
rt::forward!(StackCheckKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_stack_check_kind);
rt::forward!(*const WriteBarrierKind as FastHashCombineWriteBarrierKind<optional<u8>, i32, u8, bool, TrustedPointerTag, i32, u8>: fast_hash_combine(v: Self, vs: *const optional<u8>, vs_2: i32, vs_3: u8, vs_4: bool, vs_5: TrustedPointerTag) -> usize = fast_hash_combine_with_v_write_barrier_kind_atomic_memory_order);
rt::forward!(ArraySetOpKind as FastHashCombineArraySetOpKind: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_array_set_op_kind);
rt::forward!(BigIntBinopOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_bigint_binop_op_kind);
rt::forward!(BigIntComparisonOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_bigint_comparison_op_kind);
rt::forward!(BigIntUnaryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_bigint_unary_op_kind);
rt::forward!(ChangeOpKind as FastHashCombineChangeOpKind<ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>: fast_hash_combine(v: Self, vs: ChangeOpAssumption, vs_2: RegisterRepresentation, vs_3: RegisterRepresentation) -> usize = fast_hash_combine_with_v_change_op_kind);
rt::forward!(*const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind as FastHashCombineGrowFastElementsMode<FeedbackSource>: fast_hash_combine(v: Self, vs: *const FeedbackSource) -> usize = fast_hash_combine_with_v_js_primitive_kind_feedback_source);
rt::forward!(ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind as FastHashCombineChangeOpKind<RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>: fast_hash_combine(v: Self, vs: RegisterRepresentation, vs_2: ConvertUntaggedToJSPrimitiveOpInputInterpretation, vs_3: CheckForMinusZeroMode) -> usize = fast_hash_combine_with_v_js_primitive_kind_register_representation);
rt::forward!(DoubleArrayMinMaxOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_double_array_min_max_op_kind);
rt::forward!(FindOrderedHashEntryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_find_ordered_hash_entry_op_kind);
rt::forward!(FrameConstantOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_frame_constant_op_kind);
rt::forward!(JSStackCheckOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_js_stack_check_op_kind);
rt::forward!(*const MemoryRepresentation as FastHashCombineUsize<RegisterRepresentation, i32, u8>: fast_hash_combine(v: Self, vs: *const RegisterRepresentation, vs_2: i32, vs_3: u8) -> usize = fast_hash_combine_with_v_memory_representation_register_representation);
rt::forward!(OpIndex as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_op_index_op_index);
rt::forward!(RegisterRepresentation as FastHashCombineSimd128ReplaceLaneOpKind<BranchHint, SelectOpImplementation>: fast_hash_combine(v: Self, vs: BranchHint, vs_2: SelectOpImplementation) -> usize = fast_hash_combine_with_v_register_representation_branch_hint);
rt::forward!(RegisterRepresentation as FastHashCombineSimd128ReplaceLaneOpKind<RegisterRepresentation, TaggedBitcastOpKind>: fast_hash_combine(v: Self, vs: Self, vs_2: TaggedBitcastOpKind) -> usize = fast_hash_combine_with_v_register_representation_register_representation_tagged_bitcast_op_kind);
rt::forward!(RegisterRepresentation as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_register_representation_register_representation);
rt::forward!(SameValueOpMode as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_same_value_op_mode);
rt::forward!(Simd128BinopOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_binop_op_kind);
rt::forward!(Simd128LoadPairDeinterleaveOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_load_pair_deinterleave_op_kind);
rt::forward!(Simd128ReduceOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_reduce_op_kind);
rt::forward!(Simd128ReplaceLaneOpKind as FastHashCombineSimd128ReplaceLaneOpKind<u8, u8>: fast_hash_combine(v: Self, vs: u8, vs_2: u8) -> usize = fast_hash_combine_with_v_simd128_replace_lane_op_kind_u8);
rt::forward!(Simd128ShiftOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_shift_op_kind);
rt::forward!(*const Simd128ShuffleOpKind as FastHashCombineGrowFastElementsMode<array<u8, 16>>: fast_hash_combine(v: Self, vs: *const array<u8, 16>) -> usize = fast_hash_combine_with_v_simd128_shuffle_op_kind);
rt::forward!(Simd128SplatOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_splat_op_kind);
rt::forward!(Simd128TernaryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_ternary_op_kind);
rt::forward!(Simd128TestOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_test_op_kind);
rt::forward!(Simd128UnaryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd128_unary_op_kind);
rt::forward!(Simd256BinopOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_binop_op_kind);
rt::forward!(Simd256ShiftOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_shift_op_kind);
rt::forward!(Simd256SplatOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_splat_op_kind);
rt::forward!(Simd256TernaryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_ternary_op_kind);
rt::forward!(Simd256UnaryOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_unary_op_kind);
rt::forward!(Simd256UnpackOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_simd256_unpack_op_kind);
rt::forward!(StringAtOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_string_at_op_kind);
rt::forward!(StringComparisonOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_string_comparison_op_kind);
rt::forward!(StructSetOpKind as FastHashCombineArraySetOpKind: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_struct_set_op_kind);
rt::forward!(TaggedBitcastOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_tagged_bitcast_op_kind);
rt::forward!(TryChangeOpKind as FastHashCombineSimd128ReplaceLaneOpKind<FloatRepresentation, WordRepresentation>: fast_hash_combine(v: Self, vs: FloatRepresentation, vs_2: WordRepresentation) -> usize = fast_hash_combine_with_v_try_change_op_kind);
rt::forward!(V<Word32> as FastHashCombineOpIndex<bool, V<Word32>, bool, ()>: fast_hash_combine(v: Self, vs: bool) -> usize = fast_hash_combine_with_v_word32);
rt::forward!(Word32PairBinopOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_word32_pair_binop_op_kind);
rt::forward!(Word64AddSub128BinopOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_word64_add_sub128_binop_op_kind);
rt::forward!(Word64MulWideOpKind as FastHashCombine: fast_hash_combine(v: Self) -> usize = fast_hash_combine_with_v_word64_mul_wide_op_kind);
rt::forward!(*const ModuleTypeIndex as FastHashCombineI32I32<i32, CheckForNull, AtomicMemoryOrder, ModuleTypeIndex, AtomicMemoryOrder>: fast_hash_combine(v: Self, vs: i32, vs_2: CheckForNull, vs_3: AtomicMemoryOrder) -> usize = fast_hash_combine_with_v_module_type_index_i32);

#[inline(always)]
pub unsafe fn fast_hash_range_op_index(mut first: *const OpIndex, last: *const OpIndex) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_v_10::<usize, OpIndex>(acc, *first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_str(mut first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> usize {
    let mut acc: usize = 0;
    while !eq_wrap_iter_wrap_iter::<u8>(first, last) {
        acc = fast_hash_combine_with_v_10::<usize, u8>(acc, *first.deref());
        __wrap_iter::<*const u8>::inc(&raw mut first);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_effect_handler(mut first: *mut EffectHandler, last: *mut EffectHandler) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_v_usize_effect_handler(acc, first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_switch_op_case(mut first: *mut SwitchOpCase, last: *mut SwitchOpCase) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_v_usize_switch_op_case(&raw const acc, *first);
        first = first.add(1);
    }
    acc
}

rt::forward!(*mut EffectHandler as FastHashRange: fast_hash_range(first: Self, last: Self) -> usize = fast_hash_range_effect_handler);
rt::forward!(*mut SwitchOpCase as FastHashRange: fast_hash_range(first: Self, last: Self) -> usize = fast_hash_range_switch_op_case);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashVector<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl FastHashVector<ConstVector<OpIndex>> {
    #[inline(always)]
    pub unsafe fn call(self, v: ConstVector<OpIndex>) -> usize { fast_hash_range_op_index(v.begin(), v.end()) }
}

impl<T: Copy> FastHashVector<Vector<T>> {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector<T>) -> usize
    where
        *mut T: FastHashRange,
    {
        <*mut T as FastHashRange>::fast_hash_range(v.begin(), v.end())
    }
}

pub trait FastHashRange: Sized {
    unsafe fn fast_hash_range(first: Self, last: Self) -> usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashHandle {
    pub _empty: u8,
}

impl FastHashHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle<FeedbackCell>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashMaybeHandle {
    pub _empty: u8,
}

impl FastHashMaybeHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle<Map>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashArray<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<const N: usize> FastHashArray<array<u8, N>> {
    #[inline(always)]
    pub unsafe fn call(self, v: *const array<u8, N>) -> usize {
        fast_hash_range_str(array::<u8, N>::begin(v), array::<u8, N>::end(v))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/fast_hash.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
