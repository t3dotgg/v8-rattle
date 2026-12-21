// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::optional::optional_2;
use crate::lib::tuple::{
    TupleArrayType, TupleBinOpRegisterRepresentation, TupleBinOpStructType, TupleHandle,
    TupleLoadOpKindRegisterRepresentation, TupleLoadOpKindWriteBarrierKind, TupleNameRefWeakHomomorphicFixedArrayRef,
    TupleSimd128LaneMemoryOpMode, TupleStructTypeBool, TupleStructTypeCheckForNull,
    TupleTransitionAndStoreArrayElementOpKind, TupleUsizeNameRef, TupleValueTypeSharedFlagAtomicMemoryOrder,
    get_copy_0_2, get_copy_0_4, get_copy_0_5, get_copy_0_tuple, get_copy_1_2, get_copy_1_4, get_copy_1_5,
    get_copy_1_tuple, get_copy_2_2, get_copy_2_5, get_copy_2_6, get_copy_2_tuple, get_copy_3_2, get_copy_3_4,
    get_copy_3_tuple, get_copy_4_2, get_copy_4_tuple, get_copy_5, get_copy_handle, get_copy_tuple_5, get_copy_tuple_6,
    get_copy_tuple_7, tuple, tuple_0, tuple_1_2, tuple_1_3, tuple_1_5, tuple_4,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4,
    integer_sequence_5, integer_sequence_7,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::Vector;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType,
};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::linkage::{CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::simplified_operator::GrowFastElementsMode;
use crate::src::compiler::turboshaft::fast_hash::{
    FastHashTuple, FastHashTupleBinOp, FastHashTupleBlock, FastHashTupleJSPrimitiveKindUntaggedKind,
    FastHashTupleSwitchOpCase, FastHashTupleWordBinopDeoptOnOverflowOpKind, FastHashVector, fast_hash,
    fast_hash_combine, fast_hash_combine_with_acc, fast_hash_combine_with_value,
    fast_hash_combine_with_value_atomic_memory_order, fast_hash_combine_with_value_atomic_memory_order_optional,
    fast_hash_combine_with_value_tuple_tuple_4, fast_hash_combine_with_value_u8, fast_hash_combine_with_value_vector,
    fast_hash_combine_with_value_vector_vector, fast_hash_combine_with_value_with_2_args,
    fast_hash_combine_with_value_with_2_args_2, fast_hash_combine_with_value_with_2_args_3,
    fast_hash_combine_with_value_with_2_args_5, fast_hash_combine_with_value_with_3_args,
    fast_hash_combine_with_value_with_3_args_2, fast_hash_combine_with_value_with_3_args_3,
    fast_hash_combine_with_value_with_4_args, fast_hash_combine_with_value_with_5_args,
    fast_hash_combine_with_value_with_6_args, fast_hash_combine_with_value_with_arg,
    fast_hash_combine_with_value_with_arg_2, fast_hash_combine_with_value_with_arg_block_index,
};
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
    TupleLazyDeoptOnThrow, TupleSharedFlag, TupleSimd128ShuffleOpKind, get_copy_load_op_kind_0_memory_representation,
    get_copy_load_op_kind_1_memory_representation, get_copy_load_op_kind_2, get_copy_load_op_kind_3,
    get_copy_load_op_kind_4, get_copy_load_op_kind_5, get_copy_load_op_kind_6, get_copy_load_op_kind_7,
    get_copy_shared_flag_0, get_copy_shared_flag_1, get_copy_simd128_shuffle_op_kind_0,
    get_copy_simd128_shuffle_op_kind_1, get_copy_struct_type_0_i32, get_copy_struct_type_1_i32, get_copy_struct_type_2,
    get_copy_struct_type_3, get_copy_struct_type_4, get_copy_struct_type_5, get_copy_struct_type_6,
};
use crate::src::copies::lib::utility::{integer_sequence_6, integer_sequence_8};
use crate::src::handles::handles::Handle_2;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn call(self, v: Ptr<optional_2<u8>>) -> usize {
        if v.has_value() {
            (rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(*(*v).deref()) << 1).wrapping_add(1)
        } else {
            0
        }
    }
}

impl FastHashTuple<tuple_0> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: tuple_0) -> usize { self.impl_(v, rt::zeroed!(integer_sequence<usize>)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: tuple_0, p2: integer_sequence<usize>) -> usize { fast_hash_combine() }
}

impl FastHashTuple<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>> {
    #[inline]
    pub unsafe fn call_fast_api_call_parameters(
        self,
        v: Ptr<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>,
    ) -> usize {
        self.impl_fast_api_call_parameters(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_fast_api_call_parameters(
        self,
        v: Ptr<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_value_with_2_args_3::<Ptr<FastApiCallParameters>, _, LazyDeoptOnThrow, _, _>(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            get_copy_2_2(v),
        )
    }
}

impl FastHashTuple<TupleStructTypeCheckForNull> {
    #[inline]
    pub unsafe fn call_struct_type(self, v: Ptr<TupleStructTypeCheckForNull>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_7<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleStructTypeCheckForNull>, p2: integer_sequence_7<usize>) -> usize {
        fast_hash_combine_with_value_with_6_args(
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

impl FastHashTuple<tuple_1_3> {
    #[inline]
    pub unsafe fn call_usize(self, v: Ptr<tuple_1_3>) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple_1_3>, p2: integer_sequence_1) -> usize { *get_copy_tuple_5(v) }
}

impl FastHashTuple<TupleSharedFlag> {
    #[inline]
    pub unsafe fn call_shared_flag(self, v: Ptr<TupleSharedFlag>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleSharedFlag>, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_value_with_arg::<SharedFlag, bool, _, _>(
            get_copy_shared_flag_0(v),
            *get_copy_shared_flag_1(v),
        )
    }
}

impl FastHashTupleSwitchOpCase {
    #[inline]
    pub unsafe fn call_switch_op_case(self, v: Ptr<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>) -> usize {
        self.impl_switch_op_case(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_switch_op_case(
        self,
        v: Ptr<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_switch_op_case_vector(get_copy_0_tuple(v), *get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTuple<tuple_1_5> {
    #[inline]
    pub unsafe fn call_atomic_memory_order(self, v: Ptr<tuple_1_5>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple_1_5>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_atomic_memory_order(*get_copy_tuple_7(v))
    }
}

impl FastHashTuple<TupleHandle<Handle_2<FeedbackCell>>> {
    #[inline]
    pub unsafe fn call_feedback_cell(self, v: Ptr<TupleHandle<Handle_2<FeedbackCell>>>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleHandle<Handle_2<FeedbackCell>>>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_feedback_cell(*get_copy_handle(v))
    }
}

impl FastHashTuple<tuple_1_2> {
    #[inline]
    pub unsafe fn call_trap_id(self, v: Ptr<tuple_1_2>) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple_1_2>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_trap_id(*get_copy_tuple_6(v))
    }
}

impl FastHashTuple<TupleLoadOpKindWriteBarrierKind> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: Ptr<TupleLoadOpKindWriteBarrierKind>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_8))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleLoadOpKindWriteBarrierKind>, p2: integer_sequence_8) -> usize {
        fast_hash_combine_load_op_kind(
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

impl FastHashTuple<tuple<RegisterRepresentation, Type, bool>> {
    #[inline]
    pub unsafe fn call_register_representation(self, v: Ptr<tuple<RegisterRepresentation, Type, bool>>) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: Ptr<tuple<RegisterRepresentation, Type, bool>>,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_value_with_2_args_5(*get_copy_0_tuple(v), get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTuple<TupleSimd128ShuffleOpKind> {
    #[inline]
    pub unsafe fn call_simd128_shuffle_op_kind(self, v: Ptr<TupleSimd128ShuffleOpKind>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleSimd128ShuffleOpKind>, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_simd128_shuffle_op_kind(
            get_copy_simd128_shuffle_op_kind_0(v),
            get_copy_simd128_shuffle_op_kind_1(v),
        )
    }
}

impl FastHashTuple<TupleArrayType> {
    #[inline(always)]
    pub unsafe fn impl_array_type(self, v: Ptr<TupleArrayType>, p2: integer_sequence_4<usize>) -> usize {
        fast_hash_combine_array_type(*get_copy_0_2(v), *get_copy_1_2(v), get_copy_2_tuple(v), get_copy_3_2(v))
    }
}

impl FastHashTuple<TupleStructTypeBool> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleStructTypeBool>, p2: integer_sequence_6) -> usize {
        fast_hash_combine_struct_type_bool(
            get_copy_0_5(v),
            get_copy_1_5(v),
            *get_copy_2_6(v),
            *get_copy_3_4(v),
            *get_copy_4_2(v),
            get_copy_5(v),
        )
    }
}

impl FastHashTuple<TupleUsizeNameRef> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleUsizeNameRef>, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_usize_name_ref(
            get_copy_0_4(v),
            get_copy_1_4(v),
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
        v: Ptr<TupleNameRefWeakHomomorphicFixedArrayRef>,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_name_ref(
            get_copy_0_4(v),
            get_copy_1_4(v),
            get_copy_2_5(v),
            get_copy_3_tuple(v),
            get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleBinOpStructType> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleBinOpStructType>, p2: integer_sequence_6) -> usize {
        fast_hash_combine_with_value_with_5_args(
            get_copy_0_5(v),
            get_copy_1_5(v),
            get_copy_2_6(v),
            *get_copy_3_4(v),
            *get_copy_4_2(v),
            *get_copy_5(v),
        )
    }
}

impl FastHashTuple<TupleBinOpRegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleBinOpRegisterRepresentation>, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_bin_op_register_representation(
            *get_copy_0_4(v),
            *get_copy_1_4(v),
            *get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTupleBinOp {
    #[inline(always)]
    pub unsafe fn impl_bin_op(
        self,
        v: Ptr<tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_bin_op_value_type(*get_copy_0_2(v), *get_copy_1_2(v), get_copy_2_tuple(v), *get_copy_3_2(v))
    }
}

impl FastHashTupleBlock {
    #[inline(always)]
    pub unsafe fn impl_block(
        self,
        v: Ptr<tuple<Ptr<Block>, Ptr<Block>, Vector<EffectHandler>>>,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_block(get_copy_0_tuple(v), get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTupleJSPrimitiveKindUntaggedKind {
    #[inline(always)]
    pub unsafe fn impl_js_primitive_kind(
        self,
        v: Ptr<
            tuple_4<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >,
        >,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_value_with_3_args_3::<_, _, _, FeedbackSource, _>(
            get_copy_0_2(v),
            get_copy_1_2(v),
            get_copy_2_tuple(v),
            get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<TupleLoadOpKindRegisterRepresentation> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleLoadOpKindRegisterRepresentation>, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_with_value_with_4_args(
            get_copy_0_4(v),
            get_copy_1_4(v),
            get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleSimd128LaneMemoryOpMode> {
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleSimd128LaneMemoryOpMode>, p2: integer_sequence_5<usize>) -> usize {
        fast_hash_combine_simd128_lane_memory_op_mode(
            get_copy_0_4(v),
            get_copy_1_4(v),
            get_copy_2_5(v),
            get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

impl FastHashTuple<TupleTransitionAndStoreArrayElementOpKind> {
    #[inline(always)]
    pub unsafe fn impl_transition_and_store_array_element_op_kind(
        self,
        v: Ptr<TupleTransitionAndStoreArrayElementOpKind>,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_value_with_2_args_2(get_copy_0_tuple(v), get_copy_1_tuple(v), *get_copy_2_2(v))
    }
}

impl FastHashTupleWordBinopDeoptOnOverflowOpKind {
    #[inline(always)]
    pub unsafe fn impl_word_binop_deopt_on_overflow_op_kind(
        self,
        v: Ptr<tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>>,
        p2: integer_sequence_4<usize>,
    ) -> usize {
        fast_hash_combine_with_value_with_3_args_2::<_, _, FeedbackSource, _, _>(
            get_copy_0_2(v),
            get_copy_1_2(v),
            get_copy_2_tuple(v),
            *get_copy_3_2(v),
        )
    }
}

impl FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder> {
    #[inline(always)]
    pub unsafe fn impl_(
        self,
        v: Ptr<TupleValueTypeSharedFlagAtomicMemoryOrder>,
        p2: integer_sequence_5<usize>,
    ) -> usize {
        fast_hash_combine_with_value_atomic_memory_order_optional::<_, SharedFlag, _, _>(
            *get_copy_0_4(v),
            get_copy_1_4(v),
            get_copy_2_5(v),
            *get_copy_3_tuple(v),
            *get_copy_4_tuple(v),
        )
    }
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_trusted_pointer_tag(v: bool, vs: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_trusted_pointer_tag(vs), rt::zeroed!(fast_hash<bool>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_check_for_null(v: bool, vs: CheckForNull, vs_2: Ptr<optional_2<u8>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_check_for_null(vs, vs_2), rt::zeroed!(fast_hash<bool>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_array_type(
    v: Ptr<ArrayType>,
    vs: bool,
    vs_2: Ptr<optional_2<u8>>,
    vs_3: Ptr<SharedFlag>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args_5(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Ptr<ArrayType>>).call_2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_struct_type_bool(
    v: Ptr<Ptr<StructType>>,
    vs: Ptr<ModuleTypeIndex>,
    vs_2: i32,
    vs_3: bool,
    vs_4: CheckForNull,
    vs_5: Ptr<optional_2<u8>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_module_type_index_check_for_null(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<Ptr<StructType>>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_struct_type_check_for_null(
    v: Ptr<Ptr<StructType>>,
    vs: Ptr<ModuleTypeIndex>,
    vs_2: i32,
    vs_3: CheckForNull,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_module_type_index_atomic_memory_order(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Ptr<StructType>>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool(v: i32, vs: bool, vs_2: CheckForNull, vs_3: Ptr<optional_2<u8>>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_bool_check_for_null(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_u8(v: i32, vs: u8, vs_2: bool, vs_3: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_u8(vs, vs_2, vs_3), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_usize(v: i32, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_atomic_memory_order_optional_i32(
    v: Ptr<optional_2<u8>>,
    vs: i32,
    vs_2: u8,
    vs_3: bool,
    vs_4: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_i32_u8(vs, vs_2, vs_3, vs_4), rt::zeroed!(FastHashOptional).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_atomic_memory_order_optional_shared_flag(
    v: Ptr<optional_2<u8>>,
    vs: Ptr<SharedFlag>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value::<SharedFlag, _>(vs), rt::zeroed!(FastHashOptional).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_atomic_memory_order_optional_atomic_memory_order(v: Ptr<optional_2<u8>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashOptional).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_fast_api_call_parameters(
    v: Ptr<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>)
            .call_fast_api_call_parameters(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_struct_type_tuple(v: Ptr<TupleStructTypeCheckForNull>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleStructTypeCheckForNull>).call_struct_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_tuple(v: Ptr<tuple_1_3>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_3>).call_usize(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_shared_flag(v: Ptr<TupleSharedFlag>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleSharedFlag>).call_shared_flag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_switch_op_case_tuple(
    v: Ptr<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTupleSwitchOpCase).call_switch_op_case(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_atomic_memory_order_tuple(v: Ptr<tuple_1_5>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_5>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_feedback_cell_tuple(v: Ptr<TupleHandle<Handle_2<FeedbackCell>>>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleHandle<Handle_2<FeedbackCell>>>).call_feedback_cell(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_trap_id_tuple(v: Ptr<tuple_1_2>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_2>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_load_op_kind_tuple(v: Ptr<TupleLoadOpKindWriteBarrierKind>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLoadOpKindWriteBarrierKind>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_register_representation(v: Ptr<tuple<RegisterRepresentation, Type, bool>>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<tuple<RegisterRepresentation, Type, bool>>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_simd128_shuffle_op_kind_tuple(v: Ptr<TupleSimd128ShuffleOpKind>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSimd128ShuffleOpKind>).call_simd128_shuffle_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8(v: u8, vs: bool, vs_2: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_bool_trusted_pointer_tag(vs, vs_2),
        rt::zeroed!(fast_hash<u8>).call_u8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_i32(v: Ptr<usize>, vs: i32, vs_2: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args_5(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_name_ref(
    v: Ptr<usize>,
    vs: Ptr<NameRef>,
    vs_2: Ptr<FeedbackSource>,
    vs_3: bool,
    vs_4: Ptr<LazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args::<NameRef, FeedbackSource, _, LazyDeoptOnThrow, _, _, _>(
            vs, vs_2, vs_3, vs_4,
        ),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_effect_handler(v: usize, vs: Ptr<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_effect_handler(vs), rt::zeroed!(fast_hash<usize>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_op_index(v: usize, vs: OpIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_op_index_op_index(vs), rt::zeroed!(fast_hash<usize>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_switch_op_case(v: Ptr<usize>, vs: SwitchOpCase) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_switch_op_case(vs), rt::zeroed!(fast_hash<usize>).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_bool(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<bool>,
    vs_2: BytecodeOffset,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_2::<_, BytecodeOffset, _>(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_fast_api_call_parameters(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_fast_api_call_parameters(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_struct_type(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TupleStructTypeCheckForNull>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_struct_type_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_usize_tuple(v: Vector<OpIndex>, vs: Ptr<tuple_1_3>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_usize_tuple(vs), rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_shared_flag(v: Vector<OpIndex>, vs: Ptr<TupleSharedFlag>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_shared_flag(vs), rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_lazy_deopt_on_throw(
    v: Vector<OpIndex>,
    vs: Ptr<TupleLazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_4(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_switch_op_case(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_switch_op_case_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_atomic_memory_order(v: Vector<OpIndex>, vs: Ptr<tuple_1_5>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_atomic_memory_order_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_feedback_cell(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TupleHandle<Handle_2<FeedbackCell>>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_feedback_cell_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_trap_id(v: Vector<OpIndex>, vs: Ptr<tuple_1_2>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_trap_id_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_load_op_kind(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TupleLoadOpKindWriteBarrierKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_load_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_register_representation(
    v: Vector<OpIndex>,
    vs: Ptr<tuple<RegisterRepresentation, Type, bool>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_register_representation(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_simd128_shuffle_op_kind(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TupleSimd128ShuffleOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_simd128_shuffle_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_u32(v: Ptr<Vector<OpIndex>>, vs: u32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<u32, _>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_usize(v: Vector<OpIndex>, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_block_index_effect_handler(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<BlockIndex>,
    vs_2: Ptr<BlockIndex>,
    vs_3: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_block_index_block_index_effect_handler(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_block_index_branch_hint(
    v: Vector<OpIndex>,
    vs: BlockIndex,
    vs_2: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_block_index_block_index_branch_hint(vs, vs_2, vs_3),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_vector_ts_call_descriptor(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TSCallDescriptor>,
    vs_2: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_ts_call_descriptor(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_switch_op_case_vector(
    v: Ptr<Vector<SwitchOpCase>>,
    vs: Ptr<Block>,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<Ptr<Block>, BranchHint, _, _>(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<SwitchOpCase>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_atomic_memory_order(v: AtomicMemoryOrder) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u8>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_code_entrypoint_tag(
    v: Ptr<CodeEntrypointTag>,
    vs: Ptr<usize>,
    vs_2: Ptr<usize>,
    vs_3: Ptr<usize>,
    vs_4: Ptr<usize>,
    vs_5: Ptr<usize>,
    vs_6: usize,
    vs_7: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_6_args(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<usize>).call_code_entrypoint_tag(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_feedback_cell(v: Handle_2<FeedbackCell>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashHandle).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_map_map(v: Ptr<MaybeHandle<Map>>, vs: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_map(vs), rt::zeroed!(FastHashMaybeHandle).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_map(v: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashMaybeHandle).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_trusted_pointer_tag(v: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u16>).call_trusted_pointer_tag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_call_descriptor_kind(
    v: Ptr<CallDescriptorKind>,
    vs: Ptr<CodeEntrypointTag>,
    vs_2: Ptr<usize>,
    vs_3: Ptr<usize>,
    vs_4: Ptr<usize>,
    vs_5: Ptr<usize>,
    vs_6: Ptr<usize>,
    vs_7: usize,
    vs_8: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_code_entrypoint_tag(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(fast_hash<CallDescriptorKind>).call_call_descriptor_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_check_for_null(v: CheckForNull, vs: Ptr<optional_2<u8>>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_atomic_memory_order_optional_atomic_memory_order(vs),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_name_ref(
    v: Ptr<NameRef>,
    vs: Ptr<WeakHomomorphicFixedArrayRef>,
    vs_2: Ptr<i32>,
    vs_3: Ptr<bool>,
    vs_4: Ptr<FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_weak_homomorphic_fixed_array_ref(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<NameRef>).call_2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_trap_id(v: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_weak_homomorphic_fixed_array_ref(
    v: Ptr<WeakHomomorphicFixedArrayRef>,
    vs: Ptr<i32>,
    vs_2: Ptr<bool>,
    vs_3: Ptr<FeedbackSource>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args::<_, _, FeedbackSource, _>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<WeakHomomorphicFixedArrayRef>).call_2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_write_barrier_kind(
    v: Ptr<WriteBarrierKind>,
    vs: Ptr<optional_2<u8>>,
    vs_2: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_atomic_memory_order_optional_i32(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bin_op_register_representation(
    v: AtomicRMWOpBinOp,
    vs: RegisterRepresentation,
    vs_2: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args::<
            RegisterRepresentation,
            MemoryRepresentation,
            _,
            RegisterRepresentation,
            _,
            _,
            _,
        >(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bin_op_value_type(
    v: AtomicRMWOpBinOp,
    vs: ValueType,
    vs_2: Ptr<SharedFlag>,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order::<_, SharedFlag, _>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_block(v: Ptr<Ptr<Block>>, vs: Ptr<Ptr<Block>>, vs_2: Vector<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_vector(vs, vs_2),
        rt::zeroed!(fast_hash<Ptr<Block>>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_block_index_usize(v: BlockIndex, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(FastHashBlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_block_index_effect_handler(v: Ptr<BlockIndex>, vs: Vector<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value_vector_vector(vs), rt::zeroed!(FastHashBlockIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_block_index_block_index_effect_handler(
    v: Ptr<BlockIndex>,
    vs: Ptr<BlockIndex>,
    vs_2: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_block_index_effect_handler(vs, vs_2),
        rt::zeroed!(FastHashBlockIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_block_index_block_index_branch_hint(
    v: BlockIndex,
    vs: BlockIndex,
    vs_2: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_block_index(vs, vs_2),
        rt::zeroed!(FastHashBlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_effect_handler(v: Ptr<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), Ptr::to(&mut rt::zeroed!(FastHashEffectHandler)).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_load_op_kind(
    v: Ptr<LoadOpKind>,
    vs: Ptr<MemoryRepresentation>,
    vs_2: Ptr<WriteBarrierKind>,
    vs_3: Ptr<optional_2<u8>>,
    vs_4: i32,
    vs_5: u8,
    vs_6: bool,
    vs_7: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_memory_representation(vs, vs_2, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_memory_representation(
    v: Ptr<MemoryRepresentation>,
    vs: Ptr<WriteBarrierKind>,
    vs_2: Ptr<optional_2<u8>>,
    vs_3: i32,
    vs_4: u8,
    vs_5: bool,
    vs_6: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_write_barrier_kind(vs, vs_2, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_i32(
    v: Ptr<OpIndex>,
    vs: i32,
    vs_2: ModuleTypeIndex,
    vs_3: u8,
    vs_4: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args::<i32, ModuleTypeIndex, _, bool, _, _, _>(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(FastHashOpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_op_index_op_index(v: OpIndex) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashOpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_bool(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<bool>,
    vs_3: BytecodeOffset,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_bool(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_fast_api_call_parameters(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple<Ptr<FastApiCallParameters>, RegisterRepresentation, LazyDeoptOnThrow>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_fast_api_call_parameters(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_struct_type(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TupleStructTypeCheckForNull>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_struct_type(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_usize_tuple(v: Ptr<Opcode>, vs: Vector<OpIndex>, vs_2: Ptr<tuple_1_3>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_usize_tuple(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_shared_flag(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<TupleSharedFlag>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_shared_flag(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_lazy_deopt_on_throw(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<TupleLazyDeoptOnThrow>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_lazy_deopt_on_throw(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_switch_op_case(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_switch_op_case(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_atomic_memory_order(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple_1_5>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_atomic_memory_order(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_feedback_cell(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TupleHandle<Handle_2<FeedbackCell>>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_feedback_cell(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_trap_id(v: Ptr<Opcode>, vs: Vector<OpIndex>, vs_2: Ptr<tuple_1_2>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_trap_id(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_load_op_kind(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TupleLoadOpKindWriteBarrierKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_load_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_register_representation(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple<RegisterRepresentation, Type, bool>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_register_representation(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_simd128_shuffle_op_kind(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TupleSimd128ShuffleOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_simd128_shuffle_op_kind(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_usize(v: Ptr<Opcode>, vs: Vector<OpIndex>, vs_2: usize) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_usize(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_block_index_effect_handler(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<BlockIndex>,
    vs_3: Ptr<BlockIndex>,
    vs_4: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_block_index_effect_handler(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_block_index_branch_hint(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: BlockIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_block_index_branch_hint(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_opcode_ts_call_descriptor(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TSCallDescriptor>,
    vs_3: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_op_index_vector_ts_call_descriptor(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_simd128_lane_memory_op_mode(
    v: Ptr<Simd128LaneMemoryOpMode>,
    vs: Ptr<LoadOpKind>,
    vs_2: Ptr<LaneKind>,
    vs_3: Ptr<u8>,
    vs_4: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args_3::<_, _, _, i32, _>(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<Simd128LaneMemoryOpMode>).call_simd128_lane_memory_op_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_simd128_shuffle_op_kind(v: Ptr<Simd128ShuffleOpKind>, vs: Ptr<array<u8, 16>>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8(vs),
        rt::zeroed!(fast_hash<Simd128ShuffleOpKind>).call_simd128_shuffle_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_switch_op_case(v: SwitchOpCase) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), Ptr::to(&mut rt::zeroed!(FastHashSwitchOpCase)).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ts_call_descriptor(v: Ptr<TSCallDescriptor>, vs: OpEffects) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<OpEffects, _>(vs),
        Ptr::to(&mut rt::zeroed!(FastHashTSCallDescriptor)).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_type(v: Ptr<Type>, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_value::<bool, _>(vs), rt::zeroed!(FastHashType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_module_type_index_check_for_null(
    v: Ptr<ModuleTypeIndex>,
    vs: i32,
    vs_2: bool,
    vs_3: CheckForNull,
    vs_4: Ptr<optional_2<u8>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_i32_bool(vs, vs_2, vs_3, vs_4),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_module_type_index_atomic_memory_order_optional(
    v: Ptr<ModuleTypeIndex>,
    vs: i32,
    vs_2: CheckForNull,
    vs_3: Ptr<optional_2<u8>>,
    vs_4: WriteBarrierKind,
    vs_5: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_optional::<_, CheckForNull, _, _>(vs, vs_2, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_module_type_index_atomic_memory_order(
    v: Ptr<ModuleTypeIndex>,
    vs: i32,
    vs_2: CheckForNull,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order::<_, CheckForNull, _>(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_range_op_index(mut first: Ptr<OpIndex>, last: Ptr<OpIndex>) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_op_index(acc, *first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_str(first: __wrap_iter<Ptr<u8>>, last: __wrap_iter<Ptr<u8>>) -> usize {
    let mut acc: usize = 0;
    while !eq_wrap_iter(first, last) {
        acc = fast_hash_combine_with_value_with_arg::<usize, u8, _, _>(acc, *first.deref());
        first.inc();
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_effect_handler(mut first: Ptr<EffectHandler>, last: Ptr<EffectHandler>) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_effect_handler(acc, first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_switch_op_case(mut first: Ptr<SwitchOpCase>, last: Ptr<SwitchOpCase>) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_switch_op_case(acc.p(), *first);
        first = first.add(1);
    }
    acc
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashHandle {
    pub _empty: u8,
}

impl FastHashHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle_2<FeedbackCell>) -> usize {
        rt::zeroed!(fast_hash<usize>).call(v.base.address())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashMaybeHandle {
    pub _empty: u8,
}

impl FastHashMaybeHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle<Map>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.address()) }
}
