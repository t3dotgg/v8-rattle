// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use crate::include::v8_internal::TagRange;
use crate::lib::array::array;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::optional::optional;
use crate::lib::tuple::{
    TupleBlock, TupleBlockEffectHandler, TupleBlockSwitchOpCase, TupleBoolArrayType, TupleBoolSharedFlag,
    TupleCheckForMinusZeroMode, TupleCheckMapsFlags, TupleI32Bool, TupleInputInterpretation, TupleLazyDeoptOnThrow,
    TupleLazyDeoptOnThrowGenericBinopOpKind, TupleLazyDeoptOnThrowGenericUnopOpKind,
    TupleLazyDeoptOnThrowObjectConversion, TupleLazyDeoptOnThrowStringToCaseIntlOpKind, TupleLoadOpKind,
    TupleMapMaybeHandle, TupleMemoryRepresentationAtomicMemoryOrder, TupleMemoryRepresentationI32,
    TupleModuleTypeIndexBool, TupleModuleTypeIndexCheckForNull, TupleNameRef, TupleRegisterRepresentationBinOp,
    TupleRegisterRepresentationFastApiCallParameters, TupleRegisterRepresentationI32,
    TupleSharedFlagStrongAliasCheckForNull, TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder, TupleStructTypePtr,
    TupleTransformKind, TupleTransformKind_2, TupleTrustedPointerTagRange, TupleType, TupleUntaggedKind,
    TupleValueType, TupleWeakHomomorphicFixedArrayRefBool, TupleWordRepresentation, get_t, get_t_0_2, get_t_0_4,
    get_t_0_8, get_t_0_i32, get_t_0_tuple, get_t_0_tuple_2, get_t_1, get_t_1_3, get_t_1_7, get_t_1_i32, get_t_1_tuple,
    get_t_1_tuple_2, get_t_2_2, get_t_2_4, get_t_2_8, get_t_2_i32, get_t_2_tuple, get_t_3, get_t_3_2, get_t_3_tuple,
    get_t_3_tuple_2, get_t_4, get_t_4_i32, get_t_4_tuple, get_t_5, get_t_5_tuple_2, get_t_6_i32, tuple, tuple_2,
    tuple_3, tuple_4, tuple_5,
};
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequence0_2_2, IntegerSequenceUsize, integer_sequence,
    integer_sequence_2, integer_sequence_3,
};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{HashValue, HashValue_2, HashWord32, hash};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType,
};
use crate::src::compiler::common_operator;
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::linkage::{CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::simplified_operator::{CheckMapsFlag, GrowFastElementsMode};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, FastHashBlockIndex, FastHashOpIndex, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, Call, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind,
    ComparisonOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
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
    get_t_0_load_op_kind, get_t_1_load_op_kind, get_t_2_load_op_kind, get_t_3_load_op_kind, get_t_4_load_op_kind,
    get_t_5_load_op_kind, get_t_6_load_op_kind, get_t_7_load_op_kind,
};
use crate::src::copies::lib::utility::{IntegerSequenceUsize1, IntegerSequenceUsize1_6_5};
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

pub type FastHashCallDescriptorFlag = fast_hash<Flags<CallDescriptorFlag, u32>>;

pub type FastHashCheckMapsFlags = fast_hash<Flags<CheckMapsFlag, u8>>;

pub type FastHashSharedFlag = fast_hash<StrongAlias<SharedFlagTag, bool>>;

pub type FastHashLazyDeoptOnThrow = fast_hash<StrongAlias<LazyDeoptOnThrowTag, bool>>;

pub type FastHashWord32 = fast_hash<V<WordWithBits<32>>>;

impl<T: Copy> fast_hash<T> {
    #[inline]
    pub unsafe fn call(self, v: T) -> usize
    where
        T: HashValue,
    {
        rt::zeroed::<hash<T>>().call(v)
    }

    #[inline]
    pub unsafe fn call_2<U: Copy>(self, v: T) -> usize
    where
        T: HashValue_2<U>,
    {
        rt::zeroed::<hash<T>>().call_2::<U>(v)
    }

    #[inline]
    pub unsafe fn call_6(self, v: *const T) -> usize
    where
        T: common_operator::HashValue_2,
    {
        rt::zeroed::<hash<T>>().call_6(v)
    }

    #[inline]
    pub unsafe fn call_7(self, v: *const T) -> usize
    where
        *const T: common_operator::HashValue,
    {
        rt::zeroed::<hash<T>>().call_4(v)
    }

    #[inline]
    pub unsafe fn call_8(self, v: *const T) -> usize { rt::zeroed::<hash<T>>().call_7(v) }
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
        Flags<T, U>: flags::HashValue,
    {
        rt::zeroed::<hash<Flags<T, U>>>().call_5(v)
    }
}

impl<T: Copy> fast_hash<StrongAlias<T, bool>> {
    #[inline]
    pub unsafe fn call_4(self, v: *const StrongAlias<T, bool>) -> usize {
        rt::zeroed::<hash<StrongAlias<T, bool>>>().call_3::<T, bool>(v)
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

impl FastHashWord32 {
    #[inline]
    pub unsafe fn call_word32(self, v: V<WordWithBits<32>>) -> usize { rt::zeroed!(HashWord32).call_word32(v) }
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
pub struct FastHashAtomicMemoryOrder {
    pub _empty: u8,
}

impl FastHashAtomicMemoryOrder {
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

pub type FastHashBool = FastHashTuple<tuple_2<bool, TrapId>>;

pub type FastHashTSCallDescriptorPtrTuple = FastHashTuple<tuple_2<*const TSCallDescriptor, OpEffects>>;

pub type FastHashStructType = FastHashTuple<tuple_2<*const StructType, ModuleTypeIndex>>;

pub type FastHashU16 = FastHashTuple<tuple_2<u16, RegisterRepresentation>>;

pub type FastHashAllocationType = FastHashTuple<tuple_2<AllocationType, AllocationAlignment>>;

pub type FastHashCreateArgumentsType = FastHashTuple<tuple_2<CreateArgumentsType, i32>>;

pub type FastHashFeedbackCellHandleTuple = FastHashTuple<tuple<Handle<FeedbackCell>>>;

pub type FastHashMapRef = FastHashTuple<tuple<ZoneCompactSet<MapRef>>>;

pub type FastHashGrowFastElementsMode = FastHashTuple<tuple_2<GrowFastElementsMode, FeedbackSource>>;

pub type FastHashArgumentsLengthOpKind = FastHashTuple<tuple_2<ArgumentsLengthOpKind, i32>>;

pub type FastHashAtomicWord32PairOpKind = FastHashTuple<tuple_2<AtomicWord32PairOpKind, i32>>;

pub type FastHashBlock = FastHashTuple<tuple_2<*mut Block, bool>>;

pub type FastHashComparisonOpKind = FastHashTuple<tuple_2<ComparisonOpKind, RegisterRepresentation>>;

pub type FastHashUntaggedKind =
    FastHashTuple<tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>>;

pub type FastHashJSPrimitiveKind =
    FastHashTuple<tuple_2<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource>>;

pub type FastHashConvertOpKind = FastHashTuple<tuple_2<ConvertOpKind, ConvertOpKind>>;

pub type FastHashFloatBinopOpKind = FastHashTuple<tuple_2<FloatBinopOpKind, FloatRepresentation>>;

pub type FastHashFloatUnaryOpKind = FastHashTuple<tuple_2<FloatUnaryOpKind, FloatRepresentation>>;

pub type FastHashLoadOpKind = FastHashTuple<tuple_2<LoadOpKind, Simd128LoadPairDeinterleaveOpKind>>;

pub type FastHashNewArrayOpKind = FastHashTuple<tuple_2<NewArrayOpKind, AllocationType>>;

pub type FastHashNumericKind = FastHashTuple<tuple_2<NumericKind, FloatRepresentation>>;

pub type FastHashObjectIsOpKind = FastHashTuple<tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>>;

pub type FastHashOpEffects = FastHashTuple<tuple_2<OpEffects, bool>>;

pub type FastHashOverflowCheckedBinopOpKind = FastHashTuple<tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>>;

pub type FastHashOverflowCheckedUnaryOpKind = FastHashTuple<tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>>;

pub type FastHashShiftOpKind = FastHashTuple<tuple_2<ShiftOpKind, WordRepresentation>>;

pub type FastHashSimd128ExtractLaneOpKind = FastHashTuple<tuple_2<Simd128ExtractLaneOpKind, u8>>;

pub type FastHashSimd128ReplaceLaneOpKind = FastHashTuple<tuple_2<Simd128ReplaceLaneOpKind, u8>>;

pub type FastHashUntaggedKind_2 = FastHashTuple<
    tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
>;

pub type FastHashWordBinopOpKind = FastHashTuple<tuple_2<WordBinopOpKind, WordRepresentation>>;

pub type FastHashWordUnaryOpKind = FastHashTuple<tuple_2<WordUnaryOpKind, WordRepresentation>>;

pub type FastHashValueType = FastHashTuple<tuple_2<ValueType, TrapId>>;

impl FastHashTuple<tuple_5> {
    #[inline]
    pub unsafe fn call_tuple_5(self, v: tuple_5) -> usize {
        self.impl_usize_integer_sequence_tuple_3(v, rt::zeroed!(integer_sequence<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_usize_integer_sequence_tuple_3(self, v: tuple_5, p2: integer_sequence<usize>) -> usize {
        fast_hash_combine()
    }
}

impl FastHashBool {
    #[inline]
    pub unsafe fn call_bool(self, v: *const tuple_2<bool, TrapId>) -> usize {
        self.impl_bool(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bool(self, v: *const tuple_2<bool, TrapId>, p2: IntegerSequence0<usize>) -> usize {
        fast_hash_combine_with_v_bool_trap_id(*get_t_0_tuple_2::<bool, TrapId>(v), *get_t_1_tuple_2::<bool, TrapId>(v))
    }
}

impl<T: Copy> FastHashTuple<tuple<T>> {
    #[inline]
    pub unsafe fn call_tuple(self, v: *const tuple<T>) -> usize
    where
        T: HashValue,
    {
        self.impl__2(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline]
    pub unsafe fn call_tuple_2<U: Copy>(self, v: *const tuple<T>) -> usize
    where
        T: HashValue_2<U>,
    {
        self.impl__3::<U>(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline]
    pub unsafe fn call(self, v: *const tuple<T>) -> usize
    where
        T: FastHashCombine<T>,
    {
        self.impl_(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline]
    pub unsafe fn call_tuple_3(self, v: *const tuple<T>) -> usize
    where
        *const T: FastHashCombine<T>,
    {
        self.impl__4(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline]
    pub unsafe fn call_tuple_6(self, v: *const tuple<T>) -> usize
    where
        T: common_operator::HashValue_2,
    {
        self.impl__6(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline]
    pub unsafe fn call_tuple_7(self, v: *const tuple<T>) -> usize
    where
        *const T: common_operator::HashValue,
    {
        self.impl__7(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline(always)]
    pub unsafe fn impl__2(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        T: HashValue,
    {
        fast_hash_combine_with_v::<T>(*get_t::<T>(v))
    }

    #[inline(always)]
    pub unsafe fn impl__3<U: Copy>(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        T: HashValue_2<U>,
    {
        fast_hash_combine_with_v_2::<T, U>(*get_t::<T>(v))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        T: FastHashCombine<T>,
    {
        <T as FastHashCombine<T>>::fast_hash_combine(*get_t::<T>(v))
    }

    #[inline(always)]
    pub unsafe fn impl__4(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        *const T: FastHashCombine<T>,
    {
        <*const T as FastHashCombine<T>>::fast_hash_combine(get_t::<T>(v))
    }

    #[inline(always)]
    pub unsafe fn impl__6(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        T: common_operator::HashValue_2,
    {
        fast_hash_combine_with_v_4::<T>(get_t::<T>(v))
    }

    #[inline(always)]
    pub unsafe fn impl__7(self, v: *const tuple<T>, p2: IntegerSequenceUsize) -> usize
    where
        *const T: common_operator::HashValue,
    {
        fast_hash_combine_with_v_5::<T>(get_t::<T>(v))
    }
}

impl FastHashTuple<TupleRegisterRepresentationFastApiCallParameters> {
    #[inline]
    pub unsafe fn call_fast_api_call_parameters(
        self,
        v: *const TupleRegisterRepresentationFastApiCallParameters,
    ) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const TupleRegisterRepresentationFastApiCallParameters,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_fast_api_call_parameters_ptr(
            *get_t_0_2::<*const FastApiCallParameters, RegisterRepresentation, StrongAlias<LazyDeoptOnThrowTag, bool>>(
                v,
            ),
            *get_t_1::<*const FastApiCallParameters, RegisterRepresentation, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_2_2::<*const FastApiCallParameters, RegisterRepresentation, StrongAlias<LazyDeoptOnThrowTag, bool>>(
                v,
            ),
        )
    }
}

impl<T: Copy, U: Copy> FastHashTuple<tuple_2<T, U>> {
    #[inline]
    pub unsafe fn call_ptr_tuple<V: Copy>(self, v: *const tuple_2<T, U>) -> usize
    where
        U: HashValue,
        T: HashValue_2<V>,
    {
        self.impl_usize_integer_sequence_ptr_tuple::<V>(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_4(self, v: *const tuple_2<T, U>) -> usize
    where
        U: FastHashCombine<U>,
        T: HashValue,
    {
        self.impl_usize_integer_sequence_tuple(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_8(self, v: *const tuple_2<T, U>) -> usize
    where
        *const T: FastHashCombine_3<U>,
    {
        self.impl_usize_integer_sequence_tuple_2(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_usize_integer_sequence_ptr_tuple<V: Copy>(
        self,
        v: *const tuple_2<T, U>,
        p2: IntegerSequence0<usize>,
    ) -> usize
    where
        U: HashValue,
        T: HashValue_2<V>,
    {
        fast_hash_combine_with_v_ptr::<T, U, V>(*get_t_0_tuple_2::<T, U>(v), *get_t_1_tuple_2::<T, U>(v))
    }

    #[inline(always)]
    pub unsafe fn impl_usize_integer_sequence_tuple(self, v: *const tuple_2<T, U>, p2: IntegerSequence0<usize>) -> usize
    where
        U: FastHashCombine<U>,
        T: HashValue,
    {
        fast_hash_combine_with_v_10::<T, U, U>(*get_t_0_tuple_2::<T, U>(v), *get_t_1_tuple_2::<T, U>(v))
    }

    #[inline(always)]
    pub unsafe fn impl_usize_integer_sequence_tuple_2(
        self,
        v: *const tuple_2<T, U>,
        p2: IntegerSequence0<usize>,
    ) -> usize
    where
        *const T: FastHashCombine_3<U>,
    {
        <*const T as FastHashCombine_3<U>>::fast_hash_combine(get_t_0_tuple_2::<T, U>(v), get_t_1_tuple_2::<T, U>(v))
    }
}

impl FastHashTuple<TupleBoolArrayType> {
    #[inline]
    pub unsafe fn call_array_type(self, v: *const TupleBoolArrayType) -> usize {
        self.impl_array_type(v, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_array_type(self, v: *const TupleBoolArrayType, p2: IntegerSequence0_2<usize>) -> usize {
        fast_hash_combine_with_v_array_type_ptr(
            *get_t_0_tuple::<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>>(v),
            *get_t_1_tuple::<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>>(v),
            get_t_2_tuple::<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>>(v),
            get_t_3::<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleModuleTypeIndexBool> {
    #[inline]
    pub unsafe fn call_struct_type(self, v: *const TupleModuleTypeIndexBool) -> usize {
        self.impl_struct_type(v, rt::zeroed!(IntegerSequenceUsize1))
    }

    #[inline(always)]
    pub unsafe fn impl_struct_type(self, v: *const TupleModuleTypeIndexBool, p2: IntegerSequenceUsize1) -> usize {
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
            get_t_0_4::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            get_t_1_3::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_t_2_4::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_t_3_2::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            *get_t_4_tuple::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
            get_t_5::<*const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>>(v),
        )
    }
}

impl FastHashTuple<TupleModuleTypeIndexCheckForNull> {
    #[inline]
    pub unsafe fn call_struct_type(self, v: *const TupleModuleTypeIndexCheckForNull) -> usize {
        self.impl_6(v, rt::zeroed!(IntegerSequence0_2_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_6(self, v: *const TupleModuleTypeIndexCheckForNull, p2: IntegerSequence0_2_2<usize>) -> usize {
        fast_hash_combine_with_v_struct_type_ptr_i32(
            get_t_0_i32::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            get_t_1_i32::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            *get_t_2_i32::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            *get_t_3_tuple::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            get_t_4_i32::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            *get_t_5_tuple_2::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
            *get_t_6_i32::<
                *const StructType,
                ModuleTypeIndex,
                CheckForNull,
                optional<u8>,
                WriteBarrierKind,
                StructSetOpKind,
            >(v),
        )
    }
}

impl FastHashStructType {
    #[inline]
    pub unsafe fn call_struct_type(self, v: *const tuple_2<*const StructType, ModuleTypeIndex>) -> usize {
        self.impl_struct_type(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_struct_type(
        self,
        v: *const tuple_2<*const StructType, ModuleTypeIndex>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_struct_type_ptr_struct_type(
            *get_t_0_tuple_2::<*const StructType, ModuleTypeIndex>(v),
            *get_t_1_tuple_2::<*const StructType, ModuleTypeIndex>(v),
        )
    }
}

impl FastHashTuple<TupleI32Bool> {
    #[inline]
    pub unsafe fn call_i32(self, v: *const TupleI32Bool) -> usize {
        self.impl_i32(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_i32(self, v: *const TupleI32Bool, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_i32_i32_bool(
            get_t_0_2::<i32, i32, bool>(v),
            *get_t_1::<i32, i32, bool>(v),
            *get_t_2_2::<i32, i32, bool>(v),
        )
    }
}

impl FastHashTuple<TupleRegisterRepresentationI32> {
    #[inline]
    pub unsafe fn call_i32(self, v: *const TupleRegisterRepresentationI32) -> usize {
        self.impl_register_representation(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_register_representation(
        self,
        v: *const TupleRegisterRepresentationI32,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_i32_register_representation(
            get_t_0_2::<i32, RegisterRepresentation, *const i8>(v),
            get_t_1::<i32, RegisterRepresentation, *const i8>(v),
            *get_t_2_2::<i32, RegisterRepresentation, *const i8>(v),
        )
    }
}

impl FastHashTuple<TupleNameRef> {
    #[inline]
    pub unsafe fn call_usize(self, v: *const TupleNameRef) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(self, v: *const TupleNameRef, p2: integer_sequence_3<usize>) -> usize {
        fast_hash_combine_with_v_usize_bool(
            get_t_0_8::<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_1_7::<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_2_8::<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            *get_t_3_tuple_2::<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_4::<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
        )
    }
}

impl FastHashTuple<tuple<usize>> {
    #[inline]
    pub unsafe fn call_usize(self, v: *const tuple<usize>) -> usize {
        self.impl_usize(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline(always)]
    pub unsafe fn impl_usize(self, v: *const tuple<usize>, p2: IntegerSequenceUsize) -> usize { *get_t::<usize>(v) }
}

impl FastHashTuple<TupleBoolSharedFlag> {
    #[inline]
    pub unsafe fn call_shared_flag(self, v: *const TupleBoolSharedFlag) -> usize {
        self.impl_shared_flag_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_shared_flag_tag(self, v: *const TupleBoolSharedFlag, p2: IntegerSequence0<usize>) -> usize {
        fast_hash_combine_with_v_shared_flag_strong_alias_bool(
            get_t_0_tuple_2::<StrongAlias<SharedFlagTag, bool>, bool>(v),
            *get_t_1_tuple_2::<StrongAlias<SharedFlagTag, bool>, bool>(v),
        )
    }
}

impl FastHashTuple<TupleBlockSwitchOpCase> {
    #[inline]
    pub unsafe fn call_switch_op_case(self, v: *const TupleBlockSwitchOpCase) -> usize {
        self.impl_block(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_block(self, v: *const TupleBlockSwitchOpCase, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_switch_op_case_vector(
            get_t_0_2::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
            *get_t_1::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
            *get_t_2_2::<Vector<SwitchOpCase>, *mut Block, BranchHint>(v),
        )
    }
}

impl FastHashAllocationType {
    #[inline]
    pub unsafe fn call_allocation_type(self, v: *const tuple_2<AllocationType, AllocationAlignment>) -> usize {
        self.impl_allocation_type(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_allocation_type(
        self,
        v: *const tuple_2<AllocationType, AllocationAlignment>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_allocation_type_allocation_alignment(
            *get_t_0_tuple_2::<AllocationType, AllocationAlignment>(v),
            *get_t_1_tuple_2::<AllocationType, AllocationAlignment>(v),
        )
    }
}

impl FastHashTuple<tuple<u8>> {
    #[inline]
    pub unsafe fn call_atomic_memory_order(self, v: *const tuple<u8>) -> usize {
        self.impl_atomic_memory_order(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline(always)]
    pub unsafe fn impl_atomic_memory_order(self, v: *const tuple<u8>, p2: IntegerSequenceUsize) -> usize {
        fast_hash_combine_with_v_atomic_memory_order(*get_t::<AtomicMemoryOrder>(v))
    }
}

impl FastHashCreateArgumentsType {
    #[inline]
    pub unsafe fn call_create_arguments_type(self, v: *const tuple_2<CreateArgumentsType, i32>) -> usize {
        self.impl_create_arguments_type(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_create_arguments_type(
        self,
        v: *const tuple_2<CreateArgumentsType, i32>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_create_arguments_type(
            get_t_0_tuple_2::<CreateArgumentsType, i32>(v),
            *get_t_1_tuple_2::<CreateArgumentsType, i32>(v),
        )
    }
}

impl FastHashTuple<tuple<u32>> {
    #[inline]
    pub unsafe fn call_tuple_5(self, v: *const tuple<u32>) -> usize {
        self.impl__5(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline(always)]
    pub unsafe fn impl__5(self, v: *const tuple<u32>, p2: IntegerSequenceUsize) -> usize {
        fast_hash_combine_with_v_3(*get_t::<u32>(v))
    }
}

impl FastHashTuple<TupleLazyDeoptOnThrowObjectConversion> {
    #[inline]
    pub unsafe fn call_object_conversion(self, v: *const TupleLazyDeoptOnThrowObjectConversion) -> usize {
        self.impl_lazy_deopt_on_throw_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_lazy_deopt_on_throw_tag(
        self,
        v: *const TupleLazyDeoptOnThrowObjectConversion,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_object_conversion(
            *get_t_0_tuple_2::<ObjectConversion, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_1_tuple_2::<ObjectConversion, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleCheckMapsFlags> {
    #[inline]
    pub unsafe fn call_map_ref(self, v: *const TupleCheckMapsFlags) -> usize {
        self.impl_check_maps_flags(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_check_maps_flags(self, v: *const TupleCheckMapsFlags, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_map_ref_zone_compact_set(
            get_t_0_2::<ZoneCompactSet<MapRef>, Flags<CheckMapsFlag, u8>, FeedbackSource>(v),
            get_t_1::<ZoneCompactSet<MapRef>, Flags<CheckMapsFlag, u8>, FeedbackSource>(v),
            get_t_2_2::<ZoneCompactSet<MapRef>, Flags<CheckMapsFlag, u8>, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<TupleSharedFlagStrongAliasCheckForNull> {
    #[inline]
    pub unsafe fn call_check_for_null(self, v: *const TupleSharedFlagStrongAliasCheckForNull) -> usize {
        self.impl_shared_flag_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_shared_flag_tag(
        self,
        v: *const TupleSharedFlagStrongAliasCheckForNull,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_check_for_null_2::<StrongAlias<SharedFlagTag, bool>>(
            *get_t_0_tuple_2::<CheckForNull, StrongAlias<SharedFlagTag, bool>>(v),
            get_t_1_tuple_2::<CheckForNull, StrongAlias<SharedFlagTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleWeakHomomorphicFixedArrayRefBool> {
    #[inline]
    pub unsafe fn call_name_ref(self, v: *const TupleWeakHomomorphicFixedArrayRefBool) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(
        self,
        v: *const TupleWeakHomomorphicFixedArrayRefBool,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_v_name_ref_weak_homomorphic_fixed_array_ref(
            get_t_0_8::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_t_1_7::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_t_2_8::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_t_3_tuple_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
            get_t_4::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<tuple<i32>> {
    #[inline]
    pub unsafe fn call_trap_id(self, v: *const tuple<i32>) -> usize {
        self.impl_trap_id(v, rt::zeroed!(IntegerSequenceUsize))
    }

    #[inline(always)]
    pub unsafe fn impl_trap_id(self, v: *const tuple<i32>, p2: IntegerSequenceUsize) -> usize {
        fast_hash_combine_with_v_trap_id(*get_t::<TrapId>(v))
    }
}

impl FastHashArgumentsLengthOpKind {
    #[inline]
    pub unsafe fn call_arguments_length_op_kind(self, v: *const tuple_2<ArgumentsLengthOpKind, i32>) -> usize {
        self.impl_arguments_length_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_arguments_length_op_kind(
        self,
        v: *const tuple_2<ArgumentsLengthOpKind, i32>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_arguments_length_op_kind(
            get_t_0_tuple_2::<ArgumentsLengthOpKind, i32>(v),
            *get_t_1_tuple_2::<ArgumentsLengthOpKind, i32>(v),
        )
    }
}

impl FastHashTuple<TupleStructTypePtr> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: *const TupleStructTypePtr) -> usize {
        self.impl_bin_op_tuple(v, rt::zeroed!(IntegerSequenceUsize1))
    }

    #[inline(always)]
    pub unsafe fn impl_bin_op_tuple(self, v: *const TupleStructTypePtr, p2: IntegerSequenceUsize1) -> usize {
        fast_hash_combine_with_v_bin_op_struct_type(
            get_t_0_4::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(v),
            get_t_1_3::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(v),
            get_t_2_4::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(v),
            *get_t_3_2::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(v),
            *get_t_4_tuple::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(
                v,
            ),
            *get_t_5::<AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder>(v),
        )
    }
}

impl FastHashTuple<TupleRegisterRepresentationBinOp> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: *const TupleRegisterRepresentationBinOp) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(
        self,
        v: *const TupleRegisterRepresentationBinOp,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_v_bin_op_register_representation(
            *get_t_0_8::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_t_1_7::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_t_2_8::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_t_3_tuple_2::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
            *get_t_4::<
                AtomicRMWOpBinOp,
                RegisterRepresentation,
                MemoryRepresentation,
                MemoryAccessKind,
                RegisterRepresentation,
            >(v),
        )
    }
}

impl FastHashTuple<TupleValueType> {
    #[inline]
    pub unsafe fn call_bin_op(self, v: *const TupleValueType) -> usize {
        self.impl_bin_op(v, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_bin_op(self, v: *const TupleValueType, p2: IntegerSequence0_2<usize>) -> usize {
        fast_hash_combine_with_v_bin_op_value_type(
            *get_t_0_tuple::<AtomicRMWOpBinOp, ValueType, StrongAlias<SharedFlagTag, bool>, AtomicMemoryOrder>(v),
            *get_t_1_tuple::<AtomicRMWOpBinOp, ValueType, StrongAlias<SharedFlagTag, bool>, AtomicMemoryOrder>(v),
            get_t_2_tuple::<AtomicRMWOpBinOp, ValueType, StrongAlias<SharedFlagTag, bool>, AtomicMemoryOrder>(v),
            *get_t_3::<AtomicRMWOpBinOp, ValueType, StrongAlias<SharedFlagTag, bool>, AtomicMemoryOrder>(v),
        )
    }
}

impl FastHashAtomicWord32PairOpKind {
    #[inline]
    pub unsafe fn call_atomic_word32_pair_op_kind(self, v: *const tuple_2<AtomicWord32PairOpKind, i32>) -> usize {
        self.impl_atomic_word32_pair_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_atomic_word32_pair_op_kind(
        self,
        v: *const tuple_2<AtomicWord32PairOpKind, i32>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_atomic_word32_pair_op_kind(
            get_t_0_tuple_2::<AtomicWord32PairOpKind, i32>(v),
            *get_t_1_tuple_2::<AtomicWord32PairOpKind, i32>(v),
        )
    }
}

impl FastHashTuple<TupleBlockEffectHandler> {
    #[inline]
    pub unsafe fn call_block(self, v: *const TupleBlockEffectHandler) -> usize {
        self.impl_block(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_block(self, v: *const TupleBlockEffectHandler, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_block_ptr_effect_handler(
            get_t_0_2::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
            get_t_1::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
            *get_t_2_2::<*mut Block, *mut Block, Vector<EffectHandler>>(v),
        )
    }
}

impl FastHashTuple<TupleBlock> {
    #[inline]
    pub unsafe fn call_block(self, v: *const TupleBlock) -> usize {
        self.impl_block(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_block(self, v: *const TupleBlock, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_block_ptr_branch_hint(
            get_t_0_2::<*mut Block, *mut Block, BranchHint>(v),
            *get_t_1::<*mut Block, *mut Block, BranchHint>(v),
            *get_t_2_2::<*mut Block, *mut Block, BranchHint>(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> FastHashTuple<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn call_tuple_9(self, v: *const tuple_4<T, U, V, W>) -> usize
    where
        T: FastHashCombine_7<U, V, W>,
    {
        self.impl_3(v, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_3(self, v: *const tuple_4<T, U, V, W>, p2: IntegerSequence0_2<usize>) -> usize
    where
        T: FastHashCombine_7<U, V, W>,
    {
        <T as FastHashCombine_7<U, V, W>>::fast_hash_combine(
            *get_t_0_tuple::<T, U, V, W>(v),
            *get_t_1_tuple::<T, U, V, W>(v),
            *get_t_2_tuple::<T, U, V, W>(v),
            *get_t_3::<T, U, V, W>(v),
        )
    }
}

impl FastHashTuple<TupleCheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn call_change_or_deopt_op_kind(self, v: *const TupleCheckForMinusZeroMode) -> usize {
        self.impl_check_for_minus_zero_mode(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_check_for_minus_zero_mode(
        self,
        v: *const TupleCheckForMinusZeroMode,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_change_or_deopt_op_kind(
            get_t_0_2::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
            get_t_1::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
            get_t_2_2::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(v),
        )
    }
}

impl FastHashComparisonOpKind {
    #[inline]
    pub unsafe fn call_comparison_op_kind(self, v: *const tuple_2<ComparisonOpKind, RegisterRepresentation>) -> usize {
        self.impl_comparison_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_comparison_op_kind(
        self,
        v: *const tuple_2<ComparisonOpKind, RegisterRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_comparison_op_kind(
            *get_t_0_tuple_2::<ComparisonOpKind, RegisterRepresentation>(v),
            *get_t_1_tuple_2::<ComparisonOpKind, RegisterRepresentation>(v),
        )
    }
}

impl FastHashUntaggedKind {
    #[inline]
    pub unsafe fn call_untagged_kind(
        self,
        v: *const tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
    ) -> usize {
        self.impl_untagged_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_untagged_kind(
        self,
        v: *const tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_untagged_kind_input_assumptions(
            *get_t_0_tuple_2::<
                ConvertJSPrimitiveToUntaggedOpUntaggedKind,
                ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            >(v),
            *get_t_1_tuple_2::<
                ConvertJSPrimitiveToUntaggedOpUntaggedKind,
                ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            >(v),
        )
    }
}

impl FastHashTuple<TupleUntaggedKind> {
    #[inline]
    pub unsafe fn call_js_primitive_kind(self, v: *const TupleUntaggedKind) -> usize {
        self.impl_js_primitive_kind(v, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_js_primitive_kind(self, v: *const TupleUntaggedKind, p2: IntegerSequence0_2<usize>) -> usize {
        fast_hash_combine_with_v_js_primitive_kind_untagged_kind(
            get_t_0_tuple::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_t_1_tuple::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_t_2_tuple::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
            get_t_3::<
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
                CheckForMinusZeroMode,
                FeedbackSource,
            >(v),
        )
    }
}

impl FastHashConvertOpKind {
    #[inline]
    pub unsafe fn call_convert_op_kind(self, v: *const tuple_2<ConvertOpKind, ConvertOpKind>) -> usize {
        self.impl_convert_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_convert_op_kind(
        self,
        v: *const tuple_2<ConvertOpKind, ConvertOpKind>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_convert_op_kind_convert_op_kind(
            *get_t_0_tuple_2::<ConvertOpKind, ConvertOpKind>(v),
            *get_t_1_tuple_2::<ConvertOpKind, ConvertOpKind>(v),
        )
    }
}

impl FastHashFloatBinopOpKind {
    #[inline]
    pub unsafe fn call_float_binop_op_kind(self, v: *const tuple_2<FloatBinopOpKind, FloatRepresentation>) -> usize {
        self.impl_float_binop_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_float_binop_op_kind(
        self,
        v: *const tuple_2<FloatBinopOpKind, FloatRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_float_binop_op_kind(
            *get_t_0_tuple_2::<FloatBinopOpKind, FloatRepresentation>(v),
            *get_t_1_tuple_2::<FloatBinopOpKind, FloatRepresentation>(v),
        )
    }
}

impl FastHashFloatUnaryOpKind {
    #[inline]
    pub unsafe fn call_float_unary_op_kind(self, v: *const tuple_2<FloatUnaryOpKind, FloatRepresentation>) -> usize {
        self.impl_float_unary_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_float_unary_op_kind(
        self,
        v: *const tuple_2<FloatUnaryOpKind, FloatRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_float_unary_op_kind(
            *get_t_0_tuple_2::<FloatUnaryOpKind, FloatRepresentation>(v),
            *get_t_1_tuple_2::<FloatUnaryOpKind, FloatRepresentation>(v),
        )
    }
}

impl FastHashTuple<TupleLazyDeoptOnThrowGenericBinopOpKind> {
    #[inline]
    pub unsafe fn call_generic_binop_op_kind(self, v: *const TupleLazyDeoptOnThrowGenericBinopOpKind) -> usize {
        self.impl_lazy_deopt_on_throw_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_lazy_deopt_on_throw_tag(
        self,
        v: *const TupleLazyDeoptOnThrowGenericBinopOpKind,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_generic_binop_op_kind(
            *get_t_0_tuple_2::<GenericBinopOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_1_tuple_2::<GenericBinopOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleLazyDeoptOnThrowGenericUnopOpKind> {
    #[inline]
    pub unsafe fn call_generic_unop_op_kind(self, v: *const TupleLazyDeoptOnThrowGenericUnopOpKind) -> usize {
        self.impl_lazy_deopt_on_throw_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_lazy_deopt_on_throw_tag(
        self,
        v: *const TupleLazyDeoptOnThrowGenericUnopOpKind,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_generic_unop_op_kind(
            *get_t_0_tuple_2::<GenericUnopOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_1_tuple_2::<GenericUnopOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleTrustedPointerTagRange> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleTrustedPointerTagRange) -> usize {
        self.impl_trusted_pointer_tag_range(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_trusted_pointer_tag_range(
        self,
        v: *const TupleTrustedPointerTagRange,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_load_op_kind_trusted_pointer_tag_range(
            get_t_0_2::<LoadOpKind, TagRange, i32>(v),
            get_t_1::<LoadOpKind, TagRange, i32>(v),
            *get_t_2_2::<LoadOpKind, TagRange, i32>(v),
        )
    }
}

impl FastHashTuple<TupleMemoryRepresentationAtomicMemoryOrder> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleMemoryRepresentationAtomicMemoryOrder) -> usize {
        self.impl_6(v, rt::zeroed!(IntegerSequenceUsize1_6_5))
    }

    #[inline(always)]
    pub unsafe fn impl_6(
        self,
        v: *const TupleMemoryRepresentationAtomicMemoryOrder,
        p2: IntegerSequenceUsize1_6_5,
    ) -> usize {
        fast_hash_combine_with_v_load_op_kind_memory_representation(
            get_t_0_load_op_kind(v),
            get_t_1_load_op_kind(v),
            get_t_2_load_op_kind(v),
            get_t_3_load_op_kind(v),
            *get_t_4_load_op_kind(v),
            *get_t_5_load_op_kind(v),
            *get_t_6_load_op_kind(v),
            *get_t_7_load_op_kind(v),
        )
    }
}

impl FastHashTuple<TupleMemoryRepresentationI32> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleMemoryRepresentationI32) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(self, v: *const TupleMemoryRepresentationI32, p2: integer_sequence_3<usize>) -> usize {
        fast_hash_combine_with_v_9::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
            get_t_0_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            get_t_1_7::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            get_t_2_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            *get_t_3_tuple_2::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
            *get_t_4::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(v),
        )
    }
}

impl FastHashTuple<TupleTransformKind> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleTransformKind) -> usize {
        self.impl_transform_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_transform_kind(self, v: *const TupleTransformKind, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_load_op_kind_transform_kind(
            get_t_0_2::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
            get_t_1::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
            *get_t_2_2::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(v),
        )
    }
}

impl FastHashTuple<TupleTransformKind_2> {
    #[inline]
    pub unsafe fn call_load_op_kind(self, v: *const TupleTransformKind_2) -> usize {
        self.impl_transform_kind(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_transform_kind(self, v: *const TupleTransformKind_2, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_load_op_kind_transform_kind_2(
            get_t_0_2::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
            get_t_1::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
            *get_t_2_2::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(v),
        )
    }
}

impl FastHashNewArrayOpKind {
    #[inline]
    pub unsafe fn call_new_array_op_kind(self, v: *const tuple_2<NewArrayOpKind, AllocationType>) -> usize {
        self.impl_new_array_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_new_array_op_kind(
        self,
        v: *const tuple_2<NewArrayOpKind, AllocationType>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_new_array_op_kind(
            *get_t_0_tuple_2::<NewArrayOpKind, AllocationType>(v),
            *get_t_1_tuple_2::<NewArrayOpKind, AllocationType>(v),
        )
    }
}

impl FastHashNumericKind {
    #[inline]
    pub unsafe fn call_numeric_kind(self, v: *const tuple_2<NumericKind, FloatRepresentation>) -> usize {
        self.impl_numeric_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_numeric_kind(
        self,
        v: *const tuple_2<NumericKind, FloatRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_numeric_kind(
            *get_t_0_tuple_2::<NumericKind, FloatRepresentation>(v),
            *get_t_1_tuple_2::<NumericKind, FloatRepresentation>(v),
        )
    }
}

impl FastHashObjectIsOpKind {
    #[inline]
    pub unsafe fn call_object_is_op_kind(self, v: *const tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>) -> usize {
        self.impl_object_is_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_object_is_op_kind(
        self,
        v: *const tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_object_is_op_kind(
            *get_t_0_tuple_2::<ObjectIsOpKind, ObjectIsOpInputAssumptions>(v),
            *get_t_1_tuple_2::<ObjectIsOpKind, ObjectIsOpInputAssumptions>(v),
        )
    }
}

impl FastHashOpEffects {
    #[inline]
    pub unsafe fn call_op_effects(self, v: *const tuple_2<OpEffects, bool>) -> usize {
        self.impl_op_effects(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_op_effects(self, v: *const tuple_2<OpEffects, bool>, p2: IntegerSequence0<usize>) -> usize {
        fast_hash_combine_with_v_op_effects(
            *get_t_0_tuple_2::<OpEffects, bool>(v),
            *get_t_1_tuple_2::<OpEffects, bool>(v),
        )
    }
}

impl FastHashOverflowCheckedBinopOpKind {
    #[inline]
    pub unsafe fn call_overflow_checked_binop_op_kind(
        self,
        v: *const tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>,
    ) -> usize {
        self.impl_overflow_checked_binop_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_overflow_checked_binop_op_kind(
        self,
        v: *const tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_overflow_checked_binop_op_kind(
            *get_t_0_tuple_2::<OverflowCheckedBinopOpKind, WordRepresentation>(v),
            *get_t_1_tuple_2::<OverflowCheckedBinopOpKind, WordRepresentation>(v),
        )
    }
}

impl FastHashOverflowCheckedUnaryOpKind {
    #[inline]
    pub unsafe fn call_overflow_checked_unary_op_kind(
        self,
        v: *const tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>,
    ) -> usize {
        self.impl_overflow_checked_unary_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_overflow_checked_unary_op_kind(
        self,
        v: *const tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_overflow_checked_unary_op_kind(
            *get_t_0_tuple_2::<OverflowCheckedUnaryOpKind, WordRepresentation>(v),
            *get_t_1_tuple_2::<OverflowCheckedUnaryOpKind, WordRepresentation>(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashTuple<tuple_3<T, U, V>> {
    #[inline]
    pub unsafe fn call_tuple_10(self, v: *const tuple_3<T, U, V>) -> usize
    where
        T: FastHashCombine_4<U, V>,
    {
        self.impl_tuple(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple(self, v: *const tuple_3<T, U, V>, p2: integer_sequence_2<usize>) -> usize
    where
        T: FastHashCombine_4<U, V>,
    {
        <T as FastHashCombine_4<U, V>>::fast_hash_combine(
            *get_t_0_2::<T, U, V>(v),
            *get_t_1::<T, U, V>(v),
            *get_t_2_2::<T, U, V>(v),
        )
    }
}

impl FastHashTuple<TupleInputInterpretation> {
    #[inline]
    pub unsafe fn call_register_representation(self, v: *const TupleInputInterpretation) -> usize {
        self.impl_input_interpretation(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_input_interpretation(
        self,
        v: *const TupleInputInterpretation,
        p2: integer_sequence_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_register_representation_feedback_source(
            get_t_0_2::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
            get_t_1::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
            get_t_2_2::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(v),
        )
    }
}

impl FastHashTuple<TupleType> {
    #[inline]
    pub unsafe fn call_register_representation(self, v: *const TupleType) -> usize {
        self.impl_type(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_type(self, v: *const TupleType, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_register_representation_bool(
            *get_t_0_2::<RegisterRepresentation, Type, bool>(v),
            get_t_1::<RegisterRepresentation, Type, bool>(v),
            *get_t_2_2::<RegisterRepresentation, Type, bool>(v),
        )
    }
}

impl FastHashShiftOpKind {
    #[inline]
    pub unsafe fn call_shift_op_kind(self, v: *const tuple_2<ShiftOpKind, WordRepresentation>) -> usize {
        self.impl_shift_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_shift_op_kind(
        self,
        v: *const tuple_2<ShiftOpKind, WordRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_shift_op_kind(
            *get_t_0_tuple_2::<ShiftOpKind, WordRepresentation>(v),
            *get_t_1_tuple_2::<ShiftOpKind, WordRepresentation>(v),
        )
    }
}

impl FastHashSimd128ExtractLaneOpKind {
    #[inline]
    pub unsafe fn call_simd128_extract_lane_op_kind(self, v: *const tuple_2<Simd128ExtractLaneOpKind, u8>) -> usize {
        self.impl_simd128_extract_lane_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_simd128_extract_lane_op_kind(
        self,
        v: *const tuple_2<Simd128ExtractLaneOpKind, u8>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_simd128_extract_lane_op_kind(
            *get_t_0_tuple_2::<Simd128ExtractLaneOpKind, u8>(v),
            *get_t_1_tuple_2::<Simd128ExtractLaneOpKind, u8>(v),
        )
    }
}

impl FastHashTuple<TupleLoadOpKind> {
    #[inline]
    pub unsafe fn call_simd128_lane_memory_op_mode(self, v: *const TupleLoadOpKind) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(self, v: *const TupleLoadOpKind, p2: integer_sequence_3<usize>) -> usize {
        fast_hash_combine_with_v_simd128_lane_memory_op_mode(
            get_t_0_8::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_t_1_7::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_t_2_8::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            get_t_3_tuple_2::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
            *get_t_4::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(v),
        )
    }
}

impl FastHashSimd128ReplaceLaneOpKind {
    #[inline]
    pub unsafe fn call_simd128_replace_lane_op_kind(self, v: *const tuple_2<Simd128ReplaceLaneOpKind, u8>) -> usize {
        self.impl_simd128_replace_lane_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_simd128_replace_lane_op_kind(
        self,
        v: *const tuple_2<Simd128ReplaceLaneOpKind, u8>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_simd128_replace_lane_op_kind_simd128_replace_lane_op_kind(
            *get_t_0_tuple_2::<Simd128ReplaceLaneOpKind, u8>(v),
            *get_t_1_tuple_2::<Simd128ReplaceLaneOpKind, u8>(v),
        )
    }
}

impl FastHashTuple<TupleLazyDeoptOnThrowStringToCaseIntlOpKind> {
    #[inline]
    pub unsafe fn call_string_to_case_intl_op_kind(
        self,
        v: *const TupleLazyDeoptOnThrowStringToCaseIntlOpKind,
    ) -> usize {
        self.impl_lazy_deopt_on_throw_tag(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_lazy_deopt_on_throw_tag(
        self,
        v: *const TupleLazyDeoptOnThrowStringToCaseIntlOpKind,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_string_to_case_intl_op_kind(
            *get_t_0_tuple_2::<StringToCaseIntlOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
            get_t_1_tuple_2::<StringToCaseIntlOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>>(v),
        )
    }
}

impl FastHashTuple<TupleMapMaybeHandle> {
    #[inline]
    pub unsafe fn call_transition_and_store_array_element_op_kind(self, v: *const TupleMapMaybeHandle) -> usize {
        self.impl_map(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_map(self, v: *const TupleMapMaybeHandle, p2: integer_sequence_2<usize>) -> usize {
        fast_hash_combine_with_v_transition_and_store_array_element_op_kind(
            get_t_0_2::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
            get_t_1::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
            *get_t_2_2::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(v),
        )
    }
}

impl FastHashUntaggedKind_2 {
    #[inline]
    pub unsafe fn call_untagged_kind(
        self,
        v: *const tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
    ) -> usize {
        self.impl_untagged_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_untagged_kind(
        self,
        v: *const tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_untagged_kind_input_assumptions_2(
            *get_t_0_tuple_2::<
                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            >(v),
            *get_t_1_tuple_2::<
                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            >(v),
        )
    }
}

impl FastHashTuple<TupleWordRepresentation> {
    #[inline]
    pub unsafe fn call_word_binop_deopt_on_overflow_op_kind(self, v: *const TupleWordRepresentation) -> usize {
        self.impl_word_binop_deopt_on_overflow_op_kind(v, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_binop_deopt_on_overflow_op_kind(
        self,
        v: *const TupleWordRepresentation,
        p2: IntegerSequence0_2<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind(
            get_t_0_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            get_t_1_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            get_t_2_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(
                v,
            ),
            *get_t_3::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(v),
        )
    }
}

impl FastHashWordBinopOpKind {
    #[inline]
    pub unsafe fn call_word_binop_op_kind(self, v: *const tuple_2<WordBinopOpKind, WordRepresentation>) -> usize {
        self.impl_word_binop_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_binop_op_kind(
        self,
        v: *const tuple_2<WordBinopOpKind, WordRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_binop_op_kind(
            *get_t_0_tuple_2::<WordBinopOpKind, WordRepresentation>(v),
            *get_t_1_tuple_2::<WordBinopOpKind, WordRepresentation>(v),
        )
    }
}

impl FastHashWordUnaryOpKind {
    #[inline]
    pub unsafe fn call_word_unary_op_kind(self, v: *const tuple_2<WordUnaryOpKind, WordRepresentation>) -> usize {
        self.impl_word_unary_op_kind(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_word_unary_op_kind(
        self,
        v: *const tuple_2<WordUnaryOpKind, WordRepresentation>,
        p2: IntegerSequence0<usize>,
    ) -> usize {
        fast_hash_combine_with_v_word_unary_op_kind(
            *get_t_0_tuple_2::<WordUnaryOpKind, WordRepresentation>(v),
            *get_t_1_tuple_2::<WordUnaryOpKind, WordRepresentation>(v),
        )
    }
}

impl FastHashTuple<TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder> {
    #[inline]
    pub unsafe fn call_value_type(self, v: *const TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder) -> usize {
        self.impl_tuple_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2(
        self,
        v: *const TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder,
        p2: integer_sequence_3<usize>,
    ) -> usize {
        fast_hash_combine_with_v_value_type_atomic_memory_order_optional(
            *get_t_0_8::<ValueType, StrongAlias<SharedFlagTag, bool>, optional<u8>, WriteBarrierKind, ArraySetOpKind>(
                v,
            ),
            get_t_1_7::<ValueType, StrongAlias<SharedFlagTag, bool>, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            get_t_2_8::<ValueType, StrongAlias<SharedFlagTag, bool>, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
            *get_t_3_tuple_2::<
                ValueType,
                StrongAlias<SharedFlagTag, bool>,
                optional<u8>,
                WriteBarrierKind,
                ArraySetOpKind,
            >(v),
            *get_t_4::<ValueType, StrongAlias<SharedFlagTag, bool>, optional<u8>, WriteBarrierKind, ArraySetOpKind>(v),
        )
    }
}

impl FastHashValueType {
    #[inline]
    pub unsafe fn call_value_type(self, v: *const tuple_2<ValueType, TrapId>) -> usize {
        self.impl_value_type(v, rt::zeroed!(IntegerSequence0<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_value_type(self, v: *const tuple_2<ValueType, TrapId>, p2: IntegerSequence0<usize>) -> usize {
        fast_hash_combine_with_v_value_type_value_type(
            *get_t_0_tuple_2::<ValueType, TrapId>(v),
            *get_t_1_tuple_2::<ValueType, TrapId>(v),
        )
    }
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_atomic_memory_order(
    v: bool,
    vs: *const optional<u8>,
    vs_3: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_shared_flag(vs, vs_3),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_10<T: Copy, U: Copy, Ts0: Copy>(v: T, vs: U) -> usize
where
    U: FastHashCombine<Ts0>,
    T: HashValue,
{
    fast_hash_combine_with_acc(<U as FastHashCombine<Ts0>>::fast_hash_combine(vs), rt::zeroed::<fast_hash<T>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_bytecode_offset(v: *const bool, vs: BytecodeOffset) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<BytecodeOffset>(vs), rt::zeroed!(fast_hash<bool>).call(*v))
}

pub trait FastHashCombine_8<Ts0, T, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_3: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_check_for_null(
    v: bool,
    vs: CheckForNull,
    vs_3: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_2::<optional<u8>>(vs, vs_3),
        rt::zeroed!(fast_hash<bool>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_feedback_source(v: *const bool, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_5::<FeedbackSource>(vs), rt::zeroed!(fast_hash<bool>).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_trap_id(v: bool, vs: TrapId) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_trap_id(vs), rt::zeroed!(fast_hash<bool>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v<T: Copy>(v: T) -> usize
where
    T: HashValue,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_2<T: Copy, U: Copy>(v: T) -> usize
where
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_fast_api_call_parameters_ptr(
    v: *const FastApiCallParameters,
    vs: RegisterRepresentation,
    vs_3: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation::<
            *const StrongAlias<LazyDeoptOnThrowTag, bool>,
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(vs, vs_3),
        rt::zeroed!(fast_hash<*const FastApiCallParameters>).call_2::<FastApiCallParameters>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_ptr<T: Copy, Ts0: Copy, U: Copy>(v: T, vs: Ts0) -> usize
where
    Ts0: HashValue,
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<Ts0>(vs), rt::zeroed::<fast_hash<T>>().call_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_array_type_ptr(
    v: *const ArrayType,
    vs: bool,
    vs_3: *const optional<u8>,
    vs_4: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_atomic_memory_order(vs, vs_3, vs_4),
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
    vs_3: Ts1,
    vs_4: V,
    vs_5: Ts3,
    vs_6: W,
) -> usize
where
    U: FastHashCombine_11<Ts1, V, Ts3, W, Ts0, Ts1, Ts2, Ts4, X>,
    T: HashValue_2<Y>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombine_11<Ts1, V, Ts3, W, Ts0, Ts1, Ts2, Ts4, X>>::fast_hash_combine(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed::<fast_hash<T>>().call_2::<Y>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_ptr_i32(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: *const optional<u8>,
    vs_6: WriteBarrierKind,
    vs_7: StructSetOpKind,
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
        >(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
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
    vs_3: Ts1,
    vs_4: CheckForNull,
    vs_5: V,
) -> usize
where
    U: FastHashCombine_9<Ts1, CheckForNull, V, Ts0, Ts3>,
    T: HashValue_2<W>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombine_9<Ts1, CheckForNull, V, Ts0, Ts3>>::fast_hash_combine(vs, vs_3, vs_4, vs_5),
        rt::zeroed::<fast_hash<T>>().call_2::<W>(*v),
    )
}

pub trait FastHashCombine_11<T, U, Ts2, V, T_2, Ts0, Ts1, Ts3, W>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_3: U, vs_4: Ts2, vs_5: V) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_ptr_struct_type(v: *const StructType, vs: ModuleTypeIndex) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<ModuleTypeIndex, ModuleTypeIndex>(vs),
        rt::zeroed!(fast_hash<*const StructType>).call_2::<StructType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32<Ts0: Copy, Ts1: Copy, T: Copy, Ts2: Copy>(
    v: i32,
    vs: Ts0,
    vs_3: Ts1,
    vs_4: T,
) -> usize
where
    Ts0: FastHashCombine_8<Ts1, T, Ts2>,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine_8<Ts1, T, Ts2>>::fast_hash_combine(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

pub trait FastHashCombine_9<Ts0, Ts1, T, T_2, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_3: Ts1, vs_4: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_bool_feedback_source(
    v: *const i32,
    vs: *const bool,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_feedback_source(vs, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_bool_i32(v: i32, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_i32_bool(v: *const i32, vs: i32, vs_3: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_bool_i32(vs, vs_3),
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
pub unsafe fn fast_hash_combine_with_v_i32_check_for_null_atomic_memory_order_optional(
    v: i32,
    vs: CheckForNull,
    vs_3: *const optional<u8>,
    vs_4: WriteBarrierKind,
    vs_5: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_atomic_memory_order_optional(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_check_for_null_atomic_memory_order(
    v: i32,
    vs: CheckForNull,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_atomic_memory_order(vs, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_block(v: *const i32, vs: *mut Block) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<*mut Block, Block>(vs),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_block_index(v: i32, vs: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_register_representation(
    v: *const i32,
    vs: *const RegisterRepresentation,
    vs_3: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation_str(vs, vs_3),
        rt::zeroed!(fast_hash<i32>).call_i32(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_module_type_index(
    v: i32,
    vs: ModuleTypeIndex,
    vs_3: u8,
    vs_4: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_module_type_index_u8(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<i32>).call_i32(v),
    )
}

pub trait FastHashCombine<T>: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_i32(v: i32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<i32>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_array<const N: usize>(v: *const array<u8, N>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashU8<array<u8, N>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_i32(
    v: *const optional<u8>,
    vs: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32::<u8, bool, TrustedPointerTag, TrustedPointerTag>(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(FastHashAtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_shared_flag(
    v: *const optional<u8>,
    vs: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<SharedFlagTag>(vs),
        rt::zeroed!(FastHashAtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind<Ts1: Copy>(
    v: *const optional<u8>,
    vs: WriteBarrierKind,
    vs_3: Ts1,
) -> usize
where
    Ts1: FastHashCombine_10,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_write_barrier_kind::<Ts1>(vs, vs_3),
        rt::zeroed!(FastHashAtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_optional_atomic_memory_order(
    v: *const optional<u8>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashAtomicMemoryOrder).call(v))
}

pub trait FastHashCombine_2<T>: Sized {
    unsafe fn fast_hash_combine(v: Self) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_12(v: tuple_5) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_5>).call_tuple_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bool_tuple(v: *const tuple_2<bool, TrapId>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashBool).call_bool(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple<T: Copy>(v: *const tuple<T>) -> usize
where
    T: HashValue,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call_tuple(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_2<T: Copy, U: Copy>(v: *const tuple<T>) -> usize
where
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call_tuple_2::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_fast_api_call_parameters_ptr_tuple(
    v: *const TupleRegisterRepresentationFastApiCallParameters,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleRegisterRepresentationFastApiCallParameters>).call_fast_api_call_parameters(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_ptr_tuple<T: Copy, U: Copy, V: Copy>(v: *const tuple_2<T, U>) -> usize
where
    U: HashValue,
    T: HashValue_2<V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_2<T, U>>>().call_ptr_tuple::<V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_array_type_ptr_tuple(v: *const TupleBoolArrayType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBoolArrayType>).call_array_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_ptr_tuple(v: *const TupleModuleTypeIndexBool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleModuleTypeIndexBool>).call_struct_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_ptr_tuple_2(v: *const TupleModuleTypeIndexCheckForNull) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleModuleTypeIndexCheckForNull>).call_struct_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_struct_type_ptr_tuple_3(
    v: *const tuple_2<*const StructType, ModuleTypeIndex>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashStructType).call_struct_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_tuple(v: *const TupleI32Bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleI32Bool>).call_i32(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_i32_tuple_2(v: *const TupleRegisterRepresentationI32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleRegisterRepresentationI32>).call_i32(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_3<T: Copy>(v: *const tuple<T>) -> usize
where
    T: FastHashCombine<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_4<T: Copy>(v: *const tuple<T>) -> usize
where
    *const T: FastHashCombine<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call_tuple_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_tuple(v: *const TupleNameRef) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleNameRef>).call_usize(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_tuple_2(v: *const tuple<usize>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple<usize>>).call_usize(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_5<T: Copy, U: Copy>(v: *const tuple_2<T, U>) -> usize
where
    U: FastHashCombine<U>,
    T: HashValue,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_2<T, U>>>().call_tuple_4(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_tuple(v: *const TupleBoolSharedFlag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBoolSharedFlag>).call_shared_flag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_switch_op_case_vector_tuple(v: *const TupleBlockSwitchOpCase) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleBlockSwitchOpCase>).call_switch_op_case(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_allocation_type_tuple(
    v: *const tuple_2<AllocationType, AllocationAlignment>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashAllocationType).call_allocation_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_memory_order_tuple(v: *const tuple<u8>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple<u8>>).call_atomic_memory_order(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_create_arguments_type_tuple(
    v: *const tuple_2<CreateArgumentsType, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashCreateArgumentsType).call_create_arguments_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_6(v: *const tuple<u32>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple<u32>>).call_tuple_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_conversion_tuple(
    v: *const TupleLazyDeoptOnThrowObjectConversion,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLazyDeoptOnThrowObjectConversion>).call_object_conversion(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_ref_zone_compact_set_tuple(v: *const TupleCheckMapsFlags) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleCheckMapsFlags>).call_map_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_tuple(v: *const TupleSharedFlagStrongAliasCheckForNull) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSharedFlagStrongAliasCheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_7<T: Copy>(v: *const tuple<T>) -> usize
where
    T: common_operator::HashValue_2,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call_tuple_6(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_8<T: Copy>(v: *const tuple<T>) -> usize
where
    *const T: common_operator::HashValue,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T>>>().call_tuple_7(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_9<T: Copy, U: Copy>(v: *const tuple_2<T, U>) -> usize
where
    *const T: FastHashCombine_3<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_2<T, U>>>().call_tuple_8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_tuple(v: *const TupleWeakHomomorphicFixedArrayRefBool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleWeakHomomorphicFixedArrayRefBool>).call_name_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_trap_id_tuple(v: *const tuple<i32>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple<i32>>).call_trap_id(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_arguments_length_op_kind_tuple(
    v: *const tuple_2<ArgumentsLengthOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashArgumentsLengthOpKind).call_arguments_length_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple(v: *const TupleStructTypePtr) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleStructTypePtr>).call_bin_op(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple_2(v: *const TupleRegisterRepresentationBinOp) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleRegisterRepresentationBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_tuple_3(v: *const TupleValueType) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleValueType>).call_bin_op(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_atomic_word32_pair_op_kind_tuple(
    v: *const tuple_2<AtomicWord32PairOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashAtomicWord32PairOpKind).call_atomic_word32_pair_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_ptr_tuple(v: *const TupleBlockEffectHandler) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBlockEffectHandler>).call_block(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_ptr_tuple_2(v: *const TupleBlock) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleBlock>).call_block(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_10<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: *const tuple_4<T, U, V, W>,
) -> usize
where
    T: FastHashCombine_7<U, V, W>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_4<T, U, V, W>>>().call_tuple_9(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_or_deopt_op_kind_tuple(v: *const TupleCheckForMinusZeroMode) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleCheckForMinusZeroMode>).call_change_or_deopt_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_comparison_op_kind_tuple(
    v: *const tuple_2<ComparisonOpKind, RegisterRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashComparisonOpKind).call_comparison_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_tuple(
    v: *const tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashUntaggedKind).call_untagged_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_tuple(v: *const TupleUntaggedKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleUntaggedKind>).call_js_primitive_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_convert_op_kind_tuple(v: *const tuple_2<ConvertOpKind, ConvertOpKind>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashConvertOpKind).call_convert_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_binop_op_kind_tuple(
    v: *const tuple_2<FloatBinopOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashFloatBinopOpKind).call_float_binop_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_float_unary_op_kind_tuple(
    v: *const tuple_2<FloatUnaryOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashFloatUnaryOpKind).call_float_unary_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_binop_op_kind_tuple(
    v: *const TupleLazyDeoptOnThrowGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLazyDeoptOnThrowGenericBinopOpKind>).call_generic_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_unop_op_kind_tuple(
    v: *const TupleLazyDeoptOnThrowGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLazyDeoptOnThrowGenericUnopOpKind>).call_generic_unop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple(v: *const TupleTrustedPointerTagRange) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleTrustedPointerTagRange>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_2(
    v: *const TupleMemoryRepresentationAtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleMemoryRepresentationAtomicMemoryOrder>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_3(v: *const TupleMemoryRepresentationI32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleMemoryRepresentationI32>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_4(v: *const TupleTransformKind) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<TupleTransformKind>).call_load_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_tuple_5(v: *const TupleTransformKind_2) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleTransformKind_2>).call_load_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_new_array_op_kind_tuple(
    v: *const tuple_2<NewArrayOpKind, AllocationType>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashNewArrayOpKind).call_new_array_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_numeric_kind_tuple(
    v: *const tuple_2<NumericKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashNumericKind).call_numeric_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_is_op_kind_tuple(
    v: *const tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashObjectIsOpKind).call_object_is_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_effects_tuple(v: *const tuple_2<OpEffects, bool>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashOpEffects).call_op_effects(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_binop_op_kind_tuple(
    v: *const tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashOverflowCheckedBinopOpKind).call_overflow_checked_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_overflow_checked_unary_op_kind_tuple(
    v: *const tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashOverflowCheckedUnaryOpKind).call_overflow_checked_unary_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_11<T: Copy, U: Copy, V: Copy>(v: *const tuple_3<T, U, V>) -> usize
where
    T: FastHashCombine_4<U, V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_3<T, U, V>>>().call_tuple_10(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_tuple(v: *const TupleInputInterpretation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleInputInterpretation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_tuple_2(v: *const TupleType) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleType>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shift_op_kind_tuple(
    v: *const tuple_2<ShiftOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashShiftOpKind).call_shift_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_extract_lane_op_kind_tuple(
    v: *const tuple_2<Simd128ExtractLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashSimd128ExtractLaneOpKind).call_simd128_extract_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_lane_memory_op_mode_tuple(v: *const TupleLoadOpKind) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLoadOpKind>).call_simd128_lane_memory_op_mode(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_replace_lane_op_kind_tuple(
    v: *const tuple_2<Simd128ReplaceLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashSimd128ReplaceLaneOpKind).call_simd128_replace_lane_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_string_to_case_intl_op_kind_tuple(
    v: *const TupleLazyDeoptOnThrowStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleLazyDeoptOnThrowStringToCaseIntlOpKind>).call_string_to_case_intl_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_transition_and_store_array_element_op_kind_tuple(
    v: *const TupleMapMaybeHandle,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleMapMaybeHandle>).call_transition_and_store_array_element_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_tuple_2(
    v: *const tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashUntaggedKind_2).call_untagged_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind_tuple(
    v: *const TupleWordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleWordRepresentation>).call_word_binop_deopt_on_overflow_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_binop_op_kind_tuple(
    v: *const tuple_2<WordBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashWordBinopOpKind).call_word_binop_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word_unary_op_kind_tuple(
    v: *const tuple_2<WordUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashWordUnaryOpKind).call_word_unary_op_kind(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_tuple(
    v: *const TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed!(FastHashTuple<TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder>).call_value_type(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_tuple_2(v: *const tuple_2<ValueType, TrapId>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashValueType).call_value_type(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_u8_u8_bool(v: u8, vs: bool, vs_3: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_10::<bool, TrustedPointerTag, TrustedPointerTag>(vs, vs_3),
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
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_block_index(vs, vs_3, vs_4),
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
    vs_3: *const Ts1,
    vs_4: U,
    vs_5: V,
    vs_6: Ts4,
    vs_7: Ts5,
) -> usize
where
    *const Ts0: FastHashCombine_14<Ts1, U, V, Ts4, Ts5, Ts2, Ts3>,
    T: HashValue,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombine_14<Ts1, U, V, Ts4, Ts5, Ts2, Ts3>>::fast_hash_combine(
            vs, vs_3, vs_4, vs_5, vs_6, vs_7,
        ),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

pub trait FastHashCombine_14<Ts0, T, U, Ts3, Ts4, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0, vs_3: T, vs_4: U, vs_5: Ts3, vs_6: Ts4) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_usize_usize(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: usize,
    vs_6: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_9::<usize, usize, usize, usize, Flags<CallDescriptorFlag, u32>>(
            vs, vs_3, vs_4, vs_5, vs_6,
        ),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_9<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    v: *const T,
    vs: *const Ts0,
    vs_3: *const Ts1,
    vs_4: Ts2,
    vs_5: Ts3,
) -> usize
where
    *const Ts0: FastHashCombine_12<Ts1, Ts2, Ts3>,
    T: HashValue,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombine_12<Ts1, Ts2, Ts3>>::fast_hash_combine(vs, vs_3, vs_4, vs_5),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

pub trait FastHashCombine_12<Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0, vs_3: Ts1, vs_4: Ts2) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_call_descriptor_flag(
    v: *const usize,
    vs: *const usize,
    vs_3: usize,
    vs_4: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_usize_usize_call_descriptor_flag(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_usize_call_descriptor_flag(
    v: *const usize,
    vs: usize,
    vs_3: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_10::<usize, Flags<CallDescriptorFlag, u32>, Flags<CallDescriptorFlag, u32>>(vs, vs_3),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_bool(
    v: *const usize,
    vs: *const NameRef,
    vs_3: *const FeedbackSource,
    vs_4: bool,
    vs_5: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_name_ref_feedback_source(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_effect_handler(v: usize, vs: *const EffectHandler) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_6::<*const EffectHandler, FastHashEffectHandler>(vs),
        rt::zeroed!(fast_hash<usize>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_usize_switch_op_case(v: *const usize, vs: SwitchOpCase) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_6::<SwitchOpCase, FastHashSwitchOpCase>(vs),
        rt::zeroed!(fast_hash<usize>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_call_descriptor_flag(v: Flags<CallDescriptorFlag, u32>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashCallDescriptorFlag).call_3(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_maps_flags(
    v: *const Flags<CheckMapsFlag, u8>,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_5::<FeedbackSource>(vs),
        rt::zeroed!(FastHashCheckMapsFlags).call_3(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_bool(
    v: *const StrongAlias<SharedFlagTag, bool>,
    vs: bool,
) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(FastHashSharedFlag).call_4(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order_optional(
    v: *const StrongAlias<SharedFlagTag, bool>,
    vs: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind::<ArraySetOpKind>(vs, vs_3, vs_4),
        rt::zeroed!(FastHashSharedFlag).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order(
    v: *const StrongAlias<SharedFlagTag, bool>,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order(vs),
        rt::zeroed!(FastHashSharedFlag).call_4(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_strong_alias<T: Copy>(v: *const StrongAlias<T, bool>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<StrongAlias<T, bool>>>().call_4(v))
}

pub trait FastHashCombine_5<T, Ts1, Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_3: Ts1) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool(
    v: *const ConstVector<OpIndex>,
    vs: *const bool,
    vs_3: BytecodeOffset,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_bytecode_offset(vs, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector<T: Copy, Ts0: Copy>(v: ConstVector<OpIndex>, vs: T) -> usize
where
    T: FastHashCombine_2<Ts0>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombine_2<Ts0>>::fast_hash_combine(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

pub trait FastHashCombine_6<T, T_2, Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool_tuple(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<bool, TrapId>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bool_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bool_tuple_2(
    v: ConstVector<OpIndex>,
    vs: *const tuple<bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple::<bool>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple<T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<*const T>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_2::<*const T, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_fast_api_call_parameters(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleRegisterRepresentationFastApiCallParameters,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_fast_api_call_parameters_ptr_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_ptr_tuple<T: Copy, U: Copy, V: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<T, U>,
) -> usize
where
    U: HashValue,
    T: HashValue_2<V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_ptr_tuple::<T, U, V>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_array_type(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleBoolArrayType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_array_type_ptr_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_2<Ts0: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    *const Ts0: FastHashCombine_2<Ts0>,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombine_2<Ts0>>::fast_hash_combine(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_struct_type(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<*const StructType, ModuleTypeIndex>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_struct_type_ptr_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_i32(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleI32Bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_i32_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleRegisterRepresentationI32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u8<const N: usize>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<array<u8, N>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_4::<array<u8, N>>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u32_tuple(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple::<u32>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_usize_tuple(
    v: ConstVector<OpIndex>,
    vs: *const tuple<usize>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_usize_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_shared_flag(
    v: ConstVector<OpIndex>,
    vs: *const TupleBoolSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_lazy_deopt_on_throw(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_4::<StrongAlias<LazyDeoptOnThrowTag, bool>>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_switch_op_case(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleBlockSwitchOpCase,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_switch_op_case_vector_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_allocation_type(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<AllocationType, AllocationAlignment>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_allocation_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_atomic_memory_order(
    v: ConstVector<OpIndex>,
    vs: *const tuple<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_create_arguments_type(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<CreateArgumentsType, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_create_arguments_type_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_3(
    v: ConstVector<OpIndex>,
    vs: *const tuple<u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_6(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_object_conversion(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrowObjectConversion,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_object_conversion_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_4<T: Copy, U: Copy>(
    v: ConstVector<OpIndex>,
    vs: *const tuple<T>,
) -> usize
where
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_2::<T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_map_ref(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleCheckMapsFlags,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_map_ref_zone_compact_set_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_check_for_null(
    v: ConstVector<OpIndex>,
    vs: *const TupleSharedFlagStrongAliasCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_null_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_5<T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<T>,
) -> usize
where
    T: common_operator::HashValue_2,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_7::<T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_6<T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple<T>,
) -> usize
where
    *const T: common_operator::HashValue,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_8::<T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_7<T: Copy, U: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<T, U>,
) -> usize
where
    *const T: FastHashCombine_3<U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_9::<T, U>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_trap_id(
    v: ConstVector<OpIndex>,
    vs: *const tuple<i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_trap_id_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_arguments_length_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<ArgumentsLengthOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_arguments_length_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_bin_op(
    v: ConstVector<OpIndex>,
    vs: *const TupleValueType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_bin_op_tuple_3(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_atomic_word32_pair_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const tuple_2<AtomicWord32PairOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_word32_pair_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleBlockEffectHandler,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_ptr_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleBlock,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_ptr_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_change_or_deopt_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleCheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_change_or_deopt_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_comparison_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ComparisonOpKind, RegisterRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_comparison_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_untagged_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_js_primitive_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_js_primitive_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_convert_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ConvertOpKind, ConvertOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_convert_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_float_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<FloatBinopOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_float_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<FloatUnaryOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_generic_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrowGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_generic_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_generic_unop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrowGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_generic_unop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleTrustedPointerTagRange,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_2(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleTransformKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_4(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_load_op_kind_3(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleTransformKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_tuple_5(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_new_array_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<NewArrayOpKind, AllocationType>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_new_array_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_numeric_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<NumericKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_numeric_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_object_is_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_object_is_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_op_effects(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<OpEffects, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_effects_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_overflow_checked_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_overflow_checked_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_overflow_checked_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_overflow_checked_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_register_representation(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleInputInterpretation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_register_representation_2(
    v: ConstVector<OpIndex>,
    vs: *const TupleType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_shift_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ShiftOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shift_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_simd128_extract_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<Simd128ExtractLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_simd128_extract_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_simd128_replace_lane_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<Simd128ReplaceLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_simd128_replace_lane_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_string_to_case_intl_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const TupleLazyDeoptOnThrowStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_string_to_case_intl_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_transition_and_store_array_element_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleMapMaybeHandle,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transition_and_store_array_element_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_untagged_kind_2(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_binop_deopt_on_overflow_op_kind(
    v: *const ConstVector<OpIndex>,
    vs: *const TupleWordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_binop_deopt_on_overflow_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_binop_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<WordBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_binop_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_word_unary_op_kind(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<WordUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_unary_op_kind_tuple(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_value_type(
    v: ConstVector<OpIndex>,
    vs: *const tuple_2<ValueType, TrapId>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_value_type_tuple_2(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_u32(v: *const ConstVector<OpIndex>, vs: u32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v::<u32>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_usize(v: ConstVector<OpIndex>, vs: usize) -> usize {
    fast_hash_combine_with_acc(vs, rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_bool(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_3: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_bool(vs, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_branch_hint(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

pub trait FastHashCombine_13<T, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_3: T, vs_4: Ts2) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_block_index(
    v: *const ConstVector<OpIndex>,
    vs: *const BlockIndex,
    vs_3: *const BlockIndex,
    vs_4: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_block_index_effect_handler(vs, vs_3, vs_4),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_block_index_block_index_2(
    v: ConstVector<OpIndex>,
    vs: BlockIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_block_index_branch_hint(vs, vs_3, vs_4),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_ts_call_descriptor(
    v: *const ConstVector<OpIndex>,
    vs: *const TSCallDescriptor,
    vs_3: OpEffects,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_ts_call_descriptor(vs, vs_3),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_op_index(v: ConstVector<OpIndex>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call_op_index(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_effect_handler(v: Vector<EffectHandler>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashVector<Vector<EffectHandler>>).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_switch_op_case_vector(
    v: *const Vector<SwitchOpCase>,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_ptr_block(vs, vs_3),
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
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: *const usize,
    vs_7: usize,
    vs_8: Flags<CallDescriptorFlag, u32>,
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
        >(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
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
pub unsafe fn fast_hash_combine_with_v_3(v: u32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u32>).call_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_cell(v: Handle<FeedbackCell>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashFeedbackCellHandle).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_map(v: *const MaybeHandle<Map>, vs: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v_map(vs), rt::zeroed!(FastHashMap).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map(v: MaybeHandle<Map>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashMap).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_object_conversion(
    v: ObjectConversion,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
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
    Ts0: FastHashCombine<Ts0>,
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine<Ts0>>::fast_hash_combine(vs),
        rt::zeroed::<fast_hash<T>>().call_2::<U>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_trusted_pointer_tag(v: TrustedPointerTag) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u16>).call_trusted_pointer_tag(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_map_ref_zone_compact_set(
    v: *const ZoneCompactSet<MapRef>,
    vs: *const Flags<CheckMapsFlag, u8>,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_maps_flags(vs, vs_3),
        rt::zeroed!(fast_hash<ZoneCompactSet<MapRef>>).call_2::<MapRef>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_call_descriptor_kind(
    v: *const CallDescriptorKind,
    vs: *const CodeEntrypointTag,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: *const usize,
    vs_7: *const usize,
    vs_8: usize,
    vs_9: Flags<CallDescriptorFlag, u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_code_entrypoint_tag(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8, vs_9),
        rt::zeroed!(fast_hash<CallDescriptorKind>).call_call_descriptor_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(
    v: *const CheckForMinusZeroMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_5::<FeedbackSource>(vs),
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
pub unsafe fn fast_hash_combine_with_v_check_for_null_atomic_memory_order_optional(
    v: CheckForNull,
    vs: *const optional<u8>,
    vs_3: WriteBarrierKind,
    vs_4: StructSetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_write_barrier_kind::<StructSetOpKind>(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<CheckForNull>).call_check_for_null(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_check_for_null_2<Ts0: Copy>(v: CheckForNull, vs: *const Ts0) -> usize
where
    *const Ts0: FastHashCombine<Ts0>,
{
    fast_hash_combine_with_acc(
        <*const Ts0 as FastHashCombine<Ts0>>::fast_hash_combine(vs),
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
pub unsafe fn fast_hash_combine_with_v_4<T: Copy>(v: *const T) -> usize
where
    T: common_operator::HashValue_2,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_6(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_source_bool(
    v: *const FeedbackSource,
    vs: bool,
    vs_3: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_10::<
            bool,
            *const StrongAlias<LazyDeoptOnThrowTag, bool>,
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(vs, vs_3),
        rt::zeroed!(fast_hash<FeedbackSource>).call_7(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_feedback_source_check_for_minus_zero_mode(
    v: *const FeedbackSource,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_check_for_minus_zero_mode(vs),
        rt::zeroed!(fast_hash<FeedbackSource>).call_7(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_5<T: Copy>(v: *const T) -> usize
where
    *const T: common_operator::HashValue,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<fast_hash<T>>().call_7(v))
}

pub trait FastHashCombine_3<Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_grow_fast_elements_mode(
    v: *const GrowFastElementsMode,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_5::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<GrowFastElementsMode>).call_grow_fast_elements_mode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_access_kind(v: MemoryAccessKind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation(vs),
        rt::zeroed!(fast_hash<MemoryAccessKind>).call_memory_access_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_feedback_source(
    v: *const NameRef,
    vs: *const FeedbackSource,
    vs_3: bool,
    vs_4: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_feedback_source_bool(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<NameRef>).call_8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_name_ref_weak_homomorphic_fixed_array_ref(
    v: *const NameRef,
    vs: *const WeakHomomorphicFixedArrayRef,
    vs_3: *const i32,
    vs_4: *const bool,
    vs_5: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_weak_homomorphic_fixed_array_ref(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<NameRef>).call_8(v),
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
    vs_3: *const bool,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_bool_feedback_source(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<WeakHomomorphicFixedArrayRef>).call_8(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_write_barrier_kind_atomic_memory_order(
    v: *const WriteBarrierKind,
    vs: *const optional<u8>,
    vs_3: i32,
    vs_4: u8,
    vs_5: bool,
    vs_6: TrustedPointerTag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_atomic_memory_order_optional_i32(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<WriteBarrierKind>).call_write_barrier_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_write_barrier_kind<Ts0: Copy>(v: WriteBarrierKind, vs: Ts0) -> usize
where
    Ts0: FastHashCombine_10,
{
    fast_hash_combine_with_acc(
        <Ts0 as FastHashCombine_10>::fast_hash_combine(vs),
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

pub trait FastHashCombine_10: Sized {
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
    vs_3: *const ModuleTypeIndex,
    vs_4: i32,
    vs_5: CheckForNull,
    vs_6: AtomicMemoryOrder,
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
        >(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_register_representation(
    v: AtomicRMWOpBinOp,
    vs: RegisterRepresentation,
    vs_3: MemoryRepresentation,
    vs_4: MemoryAccessKind,
    vs_5: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_memory_access_kind(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<AtomicRMWOpBinOp>).call_bin_op(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_bin_op_value_type(
    v: AtomicRMWOpBinOp,
    vs: ValueType,
    vs_3: *const StrongAlias<SharedFlagTag, bool>,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_value_type_atomic_memory_order(vs, vs_3, vs_4),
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
pub unsafe fn fast_hash_combine_with_v_block_ptr_block(v: *mut Block, vs: BranchHint) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_branch_hint_branch_hint(vs),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_ptr_effect_handler(
    v: *const *mut Block,
    vs: *const *mut Block,
    vs_3: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_11::<*mut Block, Vector<EffectHandler>, Block>(vs, vs_3),
        rt::zeroed!(fast_hash<*mut Block>).call_2::<Block>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_ptr_branch_hint(
    v: *const *mut Block,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_ptr_block(vs, vs_3),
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
    vs_3: Vector<EffectHandler>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_effect_handler(vs, vs_3),
        rt::zeroed!(FastHashBlockIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_block_index_block_index_branch_hint(
    v: BlockIndex,
    vs: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_block_index_branch_hint(vs, vs_3),
        rt::zeroed!(FastHashBlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_op_assumption(
    v: ChangeOpAssumption,
    vs: RegisterRepresentation,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation::<
            RegisterRepresentation,
            RegisterRepresentation,
        >(vs, vs_3),
        rt::zeroed!(fast_hash<ChangeOpAssumption>).call_change_op_assumption(v),
    )
}

pub trait FastHashCombine_7<Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_3: Ts1, vs_4: Ts2) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_op_kind(
    v: ChangeOpKind,
    vs: ChangeOpAssumption,
    vs_3: RegisterRepresentation,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_change_op_assumption(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<ChangeOpKind>).call_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_change_or_deopt_op_kind(
    v: *const ChangeOrDeoptOpKind,
    vs: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(vs, vs_3),
        rt::zeroed!(fast_hash<ChangeOrDeoptOpKind>).call_change_or_deopt_op_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_comparison_op_kind(v: ComparisonOpKind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation(vs),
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
        fast_hash_combine_with_v_5::<FeedbackSource>(vs),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_js_primitive_kind_untagged_kind(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    vs: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs_3: *const CheckForMinusZeroMode,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_untagged_kind_check_for_minus_zero_mode(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>).call_js_primitive_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_untagged_kind_check_for_minus_zero_mode(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    vs: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_check_for_minus_zero_mode_feedback_source(vs, vs_3),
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
    vs_3: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_check_for_minus_zero_mode(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>).call_js_primitive_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_input_interpretation_feedback_source(
    v: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_5::<FeedbackSource>(vs),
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
pub unsafe fn fast_hash_combine_with_v_6<T: Copy, U: Copy>(v: T) -> usize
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
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_strong_alias::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(fast_hash<GenericBinopOpKind>).call_generic_binop_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_generic_unop_op_kind(
    v: GenericUnopOpKind,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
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
    vs: *const TagRange,
    vs_3: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_11::<TagRange, i32, TagRange>(vs, vs_3),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_memory_representation(
    v: *const LoadOpKind,
    vs: *const MemoryRepresentation,
    vs_3: *const WriteBarrierKind,
    vs_4: *const optional<u8>,
    vs_5: i32,
    vs_6: u8,
    vs_7: bool,
    vs_8: TrustedPointerTag,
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
        >(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_lane_kind(
    v: *const LoadOpKind,
    vs: *const LaneKind,
    vs_3: *const u8,
    vs_4: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_lane_kind(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_transform_kind(
    v: *const LoadOpKind,
    vs: *const Simd128LoadTransformOpTransformKind,
    vs_3: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transform_kind(vs, vs_3),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_load_op_kind_transform_kind_2(
    v: *const LoadOpKind,
    vs: *const Simd256LoadTransformOpTransformKind,
    vs_3: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_transform_kind_2(vs, vs_3),
        rt::zeroed!(fast_hash<LoadOpKind>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_representation_memory_access_kind(
    v: MemoryRepresentation,
    vs: MemoryAccessKind,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_memory_access_kind(vs, vs_3),
        rt::zeroed!(fast_hash<MemoryRepresentation>).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_memory_representation_register_representation(
    v: *const MemoryRepresentation,
    vs: *const RegisterRepresentation,
    vs_3: i32,
    vs_4: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_u8(vs, vs_3, vs_4),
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
    vs_3: ModuleTypeIndex,
    vs_4: u8,
    vs_5: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_module_type_index(vs, vs_3, vs_4, vs_5),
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
    vs_3: U,
    vs_4: Ts2,
) -> usize
where
    T: FastHashCombine_5<U, Ts2, Ts1>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombine_5<U, Ts2, Ts1>>::fast_hash_combine(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_2<T: Copy, U: Copy, Ts0: Copy, Ts1: Copy>(
    v: *const Opcode,
    vs: T,
    vs_3: U,
) -> usize
where
    T: FastHashCombine_6<U, Ts0, Ts1>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombine_6<U, Ts0, Ts1>>::fast_hash_combine(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bool(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<bool, TrapId>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bool_tuple(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bool_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bool_tuple_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple<T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple<*const T>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple::<T>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_fast_api_call_parameters(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleRegisterRepresentationFastApiCallParameters,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_fast_api_call_parameters(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_ptr_tuple<T: Copy, U: Copy, V: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<T, U>,
) -> usize
where
    U: HashValue,
    T: HashValue_2<V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_ptr_tuple::<T, U, V>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_array_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleBoolArrayType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_array_type(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_struct_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<*const StructType, ModuleTypeIndex>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_struct_type(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_i32(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleI32Bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_i32(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_i32_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleRegisterRepresentationI32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_i32_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_u8<const N: usize>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple<array<u8, N>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_u8::<N>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_u32(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple<u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_u32_tuple(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_usize_tuple(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<usize>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_usize_tuple(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_shared_flag(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleBoolSharedFlag,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_shared_flag(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_lazy_deopt_on_throw(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleLazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_lazy_deopt_on_throw(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_switch_op_case(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleBlockSwitchOpCase,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_switch_op_case(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_allocation_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<AllocationType, AllocationAlignment>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_allocation_type(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_atomic_memory_order(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_atomic_memory_order(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_create_arguments_type(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<CreateArgumentsType, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_create_arguments_type(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<u32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_3(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_object_conversion(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleLazyDeoptOnThrowObjectConversion,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_object_conversion(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_3<T: Copy, U: Copy>(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<T>,
) -> usize
where
    T: HashValue_2<U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_4::<T, U>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_map_ref(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleCheckMapsFlags,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_map_ref(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_check_for_null(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleSharedFlagStrongAliasCheckForNull,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_check_for_null(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_4<T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple<T>,
) -> usize
where
    T: common_operator::HashValue_2,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_5::<T>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_5<T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple<T>,
) -> usize
where
    *const T: common_operator::HashValue,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_6::<T>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_6<T: Copy, U: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<T, U>,
) -> usize
where
    *const T: FastHashCombine_3<U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_7::<T, U>(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_trap_id(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple<i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_trap_id(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_arguments_length_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<ArgumentsLengthOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_arguments_length_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_bin_op(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleValueType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_bin_op(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_atomic_word32_pair_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const tuple_2<AtomicWord32PairOpKind, i32>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_atomic_word32_pair_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_block(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleBlockEffectHandler,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_block(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_block_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleBlock,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_block_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_change_or_deopt_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleCheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_change_or_deopt_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_comparison_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ComparisonOpKind, RegisterRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_comparison_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_untagged_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_untagged_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_js_primitive_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleUntaggedKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_js_primitive_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_convert_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ConvertOpKind, ConvertOpKind>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_convert_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_float_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<FloatBinopOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_float_binop_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_float_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<FloatUnaryOpKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_float_unary_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_generic_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleLazyDeoptOnThrowGenericBinopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_generic_binop_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_generic_unop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleLazyDeoptOnThrowGenericUnopOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_generic_unop_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_load_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleTrustedPointerTagRange,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_load_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_load_op_kind_2(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleTransformKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_load_op_kind_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_load_op_kind_3(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleTransformKind_2,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_load_op_kind_3(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_new_array_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<NewArrayOpKind, AllocationType>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_new_array_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_numeric_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<NumericKind, FloatRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_numeric_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_object_is_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ObjectIsOpKind, ObjectIsOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_object_is_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_op_effects(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<OpEffects, bool>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_op_effects(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_overflow_checked_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<OverflowCheckedBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_overflow_checked_binop_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_overflow_checked_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<OverflowCheckedUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_overflow_checked_unary_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_register_representation(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleInputInterpretation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_register_representation(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_register_representation_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleType,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_register_representation_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_shift_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ShiftOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_shift_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_simd128_extract_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<Simd128ExtractLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_simd128_extract_lane_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_simd128_replace_lane_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<Simd128ReplaceLaneOpKind, u8>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_simd128_replace_lane_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_string_to_case_intl_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const TupleLazyDeoptOnThrowStringToCaseIntlOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_string_to_case_intl_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_transition_and_store_array_element_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleMapMaybeHandle,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_transition_and_store_array_element_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_untagged_kind_2(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_untagged_kind_2(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_word_binop_deopt_on_overflow_op_kind(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_3: *const TupleWordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_word_binop_deopt_on_overflow_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_word_binop_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<WordBinopOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_word_binop_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_word_unary_op_kind(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<WordUnaryOpKind, WordRepresentation>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_word_unary_op_kind(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_value_type(
    v: *const Opcode,
    vs: ConstVector<OpIndex>,
    vs_3: *const tuple_2<ValueType, TrapId>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_value_type(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_usize(v: *const Opcode, vs: ConstVector<OpIndex>, vs_3: usize) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_usize(vs, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_opcode<T: Copy, U: Copy, Ts3: Copy>(
    v: *const Opcode,
    vs: T,
    vs_3: U,
    vs_4: U,
    vs_5: Ts3,
) -> usize
where
    T: FastHashCombine_13<U, Ts3>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombine_13<U, Ts3>>::fast_hash_combine(vs, vs_3, vs_4, vs_5),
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
pub unsafe fn fast_hash_combine_with_v_register_representation_register_representation_str(
    v: *const RegisterRepresentation,
    vs: *const i8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_2::<*const i8, i8>(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_u8(
    v: *const RegisterRepresentation,
    vs: i32,
    vs_3: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_u8(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_register_representation<T: Copy, Ts0: Copy>(
    v: RegisterRepresentation,
    vs: T,
) -> usize
where
    T: FastHashCombine<Ts0>,
{
    fast_hash_combine_with_acc(
        <T as FastHashCombine<Ts0>>::fast_hash_combine(vs),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

pub trait FastHashCombine_4<Ts0, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_3: Ts1) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_select_op_implementation(
    v: RegisterRepresentation,
    vs: BranchHint,
    vs_3: SelectOpImplementation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_branch_hint_select_op_implementation(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_check_for_minus_zero_mode(
    v: RegisterRepresentation,
    vs: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_interpretation_check_for_minus_zero_mode(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_feedback_source(
    v: *const RegisterRepresentation,
    vs: *const ConvertWordToSmiOrDeoptOpInputInterpretation,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_input_interpretation_feedback_source(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_memory_access_kind(
    v: RegisterRepresentation,
    vs: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_memory_representation_memory_access_kind(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_tagged_bitcast_op_kind(
    v: RegisterRepresentation,
    vs: RegisterRepresentation,
    vs_3: TaggedBitcastOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_register_representation_register_representation::<
            TaggedBitcastOpKind,
            TaggedBitcastOpKind,
        >(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation_bool(
    v: RegisterRepresentation,
    vs: *const Type,
    vs_3: bool,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_type(vs, vs_3),
        rt::zeroed!(fast_hash<RegisterRepresentation>).call_register_representation(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_register_representation(v: RegisterRepresentation) -> usize {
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
pub unsafe fn fast_hash_combine_with_v_lane_kind(v: *const LaneKind, vs: *const u8, vs_3: i32) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_i32(vs, vs_3),
        rt::zeroed!(fast_hash<LaneKind>).call_lane_kind(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_simd128_lane_memory_op_mode(
    v: *const Simd128LaneMemoryOpMode,
    vs: *const LoadOpKind,
    vs_3: *const LaneKind,
    vs_4: *const u8,
    vs_5: i32,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_load_op_kind_lane_kind(vs, vs_3, vs_4, vs_5),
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
    vs_3: u8,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_u8_u8(vs, vs_3),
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
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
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
    vs_3: MaybeHandle<Map>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_map_map(vs, vs_3),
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
    vs_3: WordRepresentation,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_float_representation_word_representation(vs, vs_3),
        rt::zeroed!(fast_hash<TryChangeOpKind>).call_try_change_op_kind(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_type(v: *const Type, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(FastHashType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_word32(v: V<WordWithBits<32>>, vs: bool) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine_with_v::<bool>(vs), rt::zeroed!(FastHashWord32).call_word32(v))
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
    vs_3: *const FeedbackSource,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_word_representation_feedback_source(vs, vs_3, vs_4),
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
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_feedback_source_check_for_minus_zero_mode(vs, vs_3),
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
    vs_3: CheckForNull,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_i32_check_for_null_atomic_memory_order(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_module_type_index_u8(v: ModuleTypeIndex, vs: u8, vs_3: bool) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_u8_bool(vs, vs_3),
        rt::zeroed!(fast_hash<ModuleTypeIndex>).call_2::<ModuleTypeIndex>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_atomic_memory_order_optional(
    v: ValueType,
    vs: *const StrongAlias<SharedFlagTag, bool>,
    vs_3: *const optional<u8>,
    vs_4: WriteBarrierKind,
    vs_5: ArraySetOpKind,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order_optional(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash<ValueType>).call_2::<ValueType>(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_value_type_atomic_memory_order(
    v: ValueType,
    vs: *const StrongAlias<SharedFlagTag, bool>,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_shared_flag_strong_alias_atomic_memory_order(vs, vs_3),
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

impl FastHashCombine_8<CheckForNull, *const optional<u8>, optional<u8>> for bool {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: CheckForNull, vs_3: *const optional<u8>) -> usize {
        fast_hash_combine_with_v_bool_check_for_null(v, vs, vs_3)
    }
}

impl<U: Copy, Ts1: Copy, V: Copy, T: Copy, Ts0: Copy, Ts3: Copy, W: Copy>
    FastHashCombine_11<U, Ts1, CheckForNull, V, T, Ts0, Ts1, Ts3, W> for *const T
where
    U: FastHashCombine_9<Ts1, CheckForNull, V, Ts0, Ts3>,
    T: HashValue_2<W>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: U, vs_3: Ts1, vs_4: CheckForNull, vs_5: V) -> usize {
        fast_hash_combine_with_v_check_for_null::<T, U, Ts1, V, Ts0, Ts3, W>(v, vs, vs_3, vs_4, vs_5)
    }
}

impl<Ts0: Copy, Ts1: Copy, T: Copy, Ts2: Copy> FastHashCombine_9<Ts0, Ts1, T, i32, Ts2> for i32
where
    Ts0: FastHashCombine_8<Ts1, T, Ts2>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ts0, vs_3: Ts1, vs_4: T) -> usize {
        fast_hash_combine_with_v_i32::<Ts0, Ts1, T, Ts2>(v, vs, vs_3, vs_4)
    }
}

impl
    FastHashCombine_11<
        CheckForNull,
        *const optional<u8>,
        WriteBarrierKind,
        StructSetOpKind,
        i32,
        CheckForNull,
        optional<u8>,
        StructSetOpKind,
        (),
    > for i32
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: CheckForNull,
        vs_3: *const optional<u8>,
        vs_4: WriteBarrierKind,
        vs_5: StructSetOpKind,
    ) -> usize {
        fast_hash_combine_with_v_i32_check_for_null_atomic_memory_order_optional(v, vs, vs_3, vs_4, vs_5)
    }
}

impl FastHashCombine<i32> for i32 {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_i32_i32(v) }
}

impl<const N: usize> FastHashCombine<array<u8, N>> for *const array<u8, N> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_u8_array::<N>(v) }
}

impl FastHashCombine<optional<u8>> for *const optional<u8> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize {
        fast_hash_combine_with_v_atomic_memory_order_optional_atomic_memory_order(v)
    }
}

impl FastHashCombine_2<tuple_5> for tuple_5 {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple_12(v) }
}

impl FastHashCombine_2<TupleModuleTypeIndexBool> for *const TupleModuleTypeIndexBool {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_struct_type_ptr_tuple(v) }
}

impl FastHashCombine_2<TupleModuleTypeIndexCheckForNull> for *const TupleModuleTypeIndexCheckForNull {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_struct_type_ptr_tuple_2(v) }
}

impl<T: Copy> FastHashCombine_2<tuple<T>> for *const tuple<T>
where
    T: FastHashCombine<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple_3::<T>(v) }
}

impl FastHashCombine_2<TupleNameRef> for *const TupleNameRef {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_usize_tuple(v) }
}

impl<T: Copy, U: Copy> FastHashCombine_2<tuple_2<T, U>> for *const tuple_2<T, U>
where
    U: FastHashCombine<U>,
    T: HashValue,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple_5::<T, U>(v) }
}

impl FastHashCombine_2<TupleWeakHomomorphicFixedArrayRefBool> for *const TupleWeakHomomorphicFixedArrayRefBool {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_name_ref_tuple(v) }
}

impl FastHashCombine_2<TupleStructTypePtr> for *const TupleStructTypePtr {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_bin_op_tuple(v) }
}

impl FastHashCombine_2<TupleRegisterRepresentationBinOp> for *const TupleRegisterRepresentationBinOp {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_bin_op_tuple_2(v) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> FastHashCombine_2<tuple_4<T, U, V, W>> for *const tuple_4<T, U, V, W>
where
    T: FastHashCombine_7<U, V, W>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple_10::<T, U, V, W>(v) }
}

impl FastHashCombine_2<TupleMemoryRepresentationAtomicMemoryOrder>
    for *const TupleMemoryRepresentationAtomicMemoryOrder
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_load_op_kind_tuple_2(v) }
}

impl FastHashCombine_2<TupleMemoryRepresentationI32> for *const TupleMemoryRepresentationI32 {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_load_op_kind_tuple_3(v) }
}

impl<T: Copy, U: Copy, V: Copy> FastHashCombine_2<tuple_3<T, U, V>> for *const tuple_3<T, U, V>
where
    T: FastHashCombine_4<U, V>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tuple_11::<T, U, V>(v) }
}

impl FastHashCombine_2<TupleLoadOpKind> for *const TupleLoadOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_lane_memory_op_mode_tuple(v) }
}

impl FastHashCombine_2<TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder>
    for *const TupleSharedFlagStrongAliasValueTypeAtomicMemoryOrder
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_value_type_tuple(v) }
}

impl FastHashCombine_8<bool, TrustedPointerTag, TrustedPointerTag> for u8 {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: bool, vs_3: TrustedPointerTag) -> usize {
        fast_hash_combine_with_v_u8_u8_bool(v, vs, vs_3)
    }
}

impl FastHashCombine<u8> for u8 {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_u8(v) }
}

impl FastHashCombine_14<usize, *const usize, *const usize, usize, Flags<CallDescriptorFlag, u32>, usize, usize>
    for *const usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: Self,
        vs_3: Self,
        vs_4: Self,
        vs_5: usize,
        vs_6: Flags<CallDescriptorFlag, u32>,
    ) -> usize {
        fast_hash_combine_with_v_usize_usize_usize(v, vs, vs_3, vs_4, vs_5, vs_6)
    }
}

impl FastHashCombine_12<usize, usize, Flags<CallDescriptorFlag, u32>> for *const usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Self, vs_3: usize, vs_4: Flags<CallDescriptorFlag, u32>) -> usize {
        fast_hash_combine_with_v_usize_call_descriptor_flag(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine<Flags<CallDescriptorFlag, u32>> for Flags<CallDescriptorFlag, u32> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_call_descriptor_flag(v) }
}

impl<T: Copy> FastHashCombine<StrongAlias<T, bool>> for *const StrongAlias<T, bool> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_strong_alias::<T>(v) }
}

impl FastHashCombine_5<*const bool, BytecodeOffset, bool> for *const ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const bool, vs_3: BytecodeOffset) -> usize {
        fast_hash_combine_with_v_op_index_vector_bool(v, vs, vs_3)
    }
}

impl<T: Copy, Ts0: Copy> FastHashCombine_6<T, ConstVector<OpIndex>, Ts0> for ConstVector<OpIndex>
where
    T: FastHashCombine_2<Ts0>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize { fast_hash_combine_with_v_op_index_vector::<T, Ts0>(v, vs) }
}

impl<Ts0: Copy> FastHashCombine_6<*const Ts0, ConstVector<OpIndex>, Ts0> for *const ConstVector<OpIndex>
where
    *const Ts0: FastHashCombine_2<Ts0>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const Ts0) -> usize {
        fast_hash_combine_with_v_op_index_vector_tuple_2::<Ts0>(v, vs)
    }
}

impl FastHashCombine_6<u32, ConstVector<OpIndex>, u32> for *const ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: u32) -> usize { fast_hash_combine_with_v_op_index_vector_u32(v, vs) }
}

impl FastHashCombine_5<BlockIndex, bool, BlockIndex> for ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: BlockIndex, vs_3: bool) -> usize {
        fast_hash_combine_with_v_op_index_vector_block_index_bool(v, vs, vs_3)
    }
}

impl FastHashCombine_5<BlockIndex, BranchHint, BlockIndex> for ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: BlockIndex, vs_3: BranchHint) -> usize {
        fast_hash_combine_with_v_op_index_vector_block_index_branch_hint(v, vs, vs_3)
    }
}

impl FastHashCombine_13<*const BlockIndex, Vector<EffectHandler>> for *const ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: *const BlockIndex,
        vs_3: *const BlockIndex,
        vs_4: Vector<EffectHandler>,
    ) -> usize {
        fast_hash_combine_with_v_op_index_vector_block_index_block_index(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine_13<BlockIndex, BranchHint> for ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: BlockIndex, vs_3: BlockIndex, vs_4: BranchHint) -> usize {
        fast_hash_combine_with_v_op_index_vector_block_index_block_index_2(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine_5<*const TSCallDescriptor, OpEffects, TSCallDescriptor> for *const ConstVector<OpIndex> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const TSCallDescriptor, vs_3: OpEffects) -> usize {
        fast_hash_combine_with_v_op_index_vector_ts_call_descriptor(v, vs, vs_3)
    }
}

impl FastHashCombine<Vector<EffectHandler>> for Vector<EffectHandler> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_effect_handler(v) }
}

impl FastHashCombine<AbortReason> for AbortReason {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_abort_reason(v) }
}

impl FastHashCombine<ConvertReceiverMode> for ConvertReceiverMode {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_convert_receiver_mode(v) }
}

impl FastHashCombine<ElementsKind> for ElementsKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_elements_kind(v) }
}

impl FastHashCombine<Handle<FeedbackCell>> for Handle<FeedbackCell> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_feedback_cell(v) }
}

impl FastHashCombine<RootIndex> for RootIndex {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_root_index(v) }
}

impl FastHashCombine<TrustedPointerTag> for TrustedPointerTag {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_trusted_pointer_tag(v) }
}

impl FastHashCombine_3<FeedbackSource> for *const GrowFastElementsMode {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const FeedbackSource) -> usize {
        fast_hash_combine_with_v_grow_fast_elements_mode(v, vs)
    }
}

impl FastHashCombine<StackCheckKind> for StackCheckKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_stack_check_kind(v) }
}

impl FastHashCombine_14<optional<u8>, i32, u8, bool, TrustedPointerTag, i32, u8> for *const WriteBarrierKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: *const optional<u8>,
        vs_3: i32,
        vs_4: u8,
        vs_5: bool,
        vs_6: TrustedPointerTag,
    ) -> usize {
        fast_hash_combine_with_v_write_barrier_kind_atomic_memory_order(v, vs, vs_3, vs_4, vs_5, vs_6)
    }
}

impl FastHashCombine_10 for ArraySetOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_array_set_op_kind(v) }
}

impl FastHashCombine<BigIntBinopOpKind> for BigIntBinopOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_bigint_binop_op_kind(v) }
}

impl FastHashCombine<BigIntComparisonOpKind> for BigIntComparisonOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_bigint_comparison_op_kind(v) }
}

impl FastHashCombine<BigIntUnaryOpKind> for BigIntUnaryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_bigint_unary_op_kind(v) }
}

impl FastHashCombine_7<ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation> for ChangeOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: ChangeOpAssumption,
        vs_3: RegisterRepresentation,
        vs_4: RegisterRepresentation,
    ) -> usize {
        fast_hash_combine_with_v_change_op_kind(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine_3<FeedbackSource> for *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const FeedbackSource) -> usize {
        fast_hash_combine_with_v_js_primitive_kind_feedback_source(v, vs)
    }
}

impl FastHashCombine_7<RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>
    for ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        v: Self,
        vs: RegisterRepresentation,
        vs_3: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        vs_4: CheckForMinusZeroMode,
    ) -> usize {
        fast_hash_combine_with_v_js_primitive_kind_register_representation(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine<DoubleArrayMinMaxOpKind> for DoubleArrayMinMaxOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_double_array_min_max_op_kind(v) }
}

impl FastHashCombine<FindOrderedHashEntryOpKind> for FindOrderedHashEntryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_find_ordered_hash_entry_op_kind(v) }
}

impl FastHashCombine<FrameConstantOpKind> for FrameConstantOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_frame_constant_op_kind(v) }
}

impl FastHashCombine<JSStackCheckOpKind> for JSStackCheckOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_js_stack_check_op_kind(v) }
}

impl FastHashCombine_12<RegisterRepresentation, i32, u8> for *const MemoryRepresentation {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const RegisterRepresentation, vs_3: i32, vs_4: u8) -> usize {
        fast_hash_combine_with_v_memory_representation_register_representation(v, vs, vs_3, vs_4)
    }
}

impl FastHashCombine<OpIndex> for OpIndex {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_op_index_op_index(v) }
}

impl FastHashCombine_4<BranchHint, SelectOpImplementation> for RegisterRepresentation {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: BranchHint, vs_3: SelectOpImplementation) -> usize {
        fast_hash_combine_with_v_register_representation_select_op_implementation(v, vs, vs_3)
    }
}

impl FastHashCombine_4<RegisterRepresentation, TaggedBitcastOpKind> for RegisterRepresentation {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Self, vs_3: TaggedBitcastOpKind) -> usize {
        fast_hash_combine_with_v_register_representation_tagged_bitcast_op_kind(v, vs, vs_3)
    }
}

impl FastHashCombine<RegisterRepresentation> for RegisterRepresentation {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_register_representation(v) }
}

impl FastHashCombine<SameValueOpMode> for SameValueOpMode {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_same_value_op_mode(v) }
}

impl FastHashCombine<Simd128BinopOpKind> for Simd128BinopOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_binop_op_kind(v) }
}

impl FastHashCombine<Simd128LoadPairDeinterleaveOpKind> for Simd128LoadPairDeinterleaveOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_load_pair_deinterleave_op_kind(v) }
}

impl FastHashCombine<Simd128ReduceOpKind> for Simd128ReduceOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_reduce_op_kind(v) }
}

impl FastHashCombine_4<u8, u8> for Simd128ReplaceLaneOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: u8, vs_3: u8) -> usize {
        fast_hash_combine_with_v_simd128_replace_lane_op_kind_u8(v, vs, vs_3)
    }
}

impl FastHashCombine<Simd128ShiftOpKind> for Simd128ShiftOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_shift_op_kind(v) }
}

impl FastHashCombine_3<array<u8, 16>> for *const Simd128ShuffleOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: *const array<u8, 16>) -> usize {
        fast_hash_combine_with_v_simd128_shuffle_op_kind(v, vs)
    }
}

impl FastHashCombine<Simd128SplatOpKind> for Simd128SplatOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_splat_op_kind(v) }
}

impl FastHashCombine<Simd128TernaryOpKind> for Simd128TernaryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_ternary_op_kind(v) }
}

impl FastHashCombine<Simd128TestOpKind> for Simd128TestOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_test_op_kind(v) }
}

impl FastHashCombine<Simd128UnaryOpKind> for Simd128UnaryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd128_unary_op_kind(v) }
}

impl FastHashCombine<Simd256BinopOpKind> for Simd256BinopOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_binop_op_kind(v) }
}

impl FastHashCombine<Simd256ShiftOpKind> for Simd256ShiftOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_shift_op_kind(v) }
}

impl FastHashCombine<Simd256SplatOpKind> for Simd256SplatOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_splat_op_kind(v) }
}

impl FastHashCombine<Simd256TernaryOpKind> for Simd256TernaryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_ternary_op_kind(v) }
}

impl FastHashCombine<Simd256UnaryOpKind> for Simd256UnaryOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_unary_op_kind(v) }
}

impl FastHashCombine<Simd256UnpackOpKind> for Simd256UnpackOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_simd256_unpack_op_kind(v) }
}

impl FastHashCombine<StringAtOpKind> for StringAtOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_string_at_op_kind(v) }
}

impl FastHashCombine<StringComparisonOpKind> for StringComparisonOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_string_comparison_op_kind(v) }
}

impl FastHashCombine_10 for StructSetOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_struct_set_op_kind(v) }
}

impl FastHashCombine<TaggedBitcastOpKind> for TaggedBitcastOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_tagged_bitcast_op_kind(v) }
}

impl FastHashCombine_4<FloatRepresentation, WordRepresentation> for TryChangeOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: FloatRepresentation, vs_3: WordRepresentation) -> usize {
        fast_hash_combine_with_v_try_change_op_kind(v, vs, vs_3)
    }
}

impl FastHashCombine_6<bool, V<WordWithBits<32>>, bool> for V<WordWithBits<32>> {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: bool) -> usize { fast_hash_combine_with_v_word32(v, vs) }
}

impl FastHashCombine<Word32PairBinopOpKind> for Word32PairBinopOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_word32_pair_binop_op_kind(v) }
}

impl FastHashCombine<Word64AddSub128BinopOpKind> for Word64AddSub128BinopOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_word64_add_sub128_binop_op_kind(v) }
}

impl FastHashCombine<Word64MulWideOpKind> for Word64MulWideOpKind {
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self) -> usize { fast_hash_combine_with_v_word64_mul_wide_op_kind(v) }
}

impl FastHashCombine_9<i32, CheckForNull, AtomicMemoryOrder, ModuleTypeIndex, AtomicMemoryOrder>
    for *const ModuleTypeIndex
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: i32, vs_3: CheckForNull, vs_4: AtomicMemoryOrder) -> usize {
        fast_hash_combine_with_v_module_type_index_i32(v, vs, vs_3, vs_4)
    }
}

#[inline(always)]
pub unsafe fn fast_hash_range_op_index(mut first: *const OpIndex, last: *const OpIndex) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_with_v_10::<usize, OpIndex, OpIndex>(acc, *first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_str(mut first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> usize {
    let mut acc: usize = 0;
    while !eq_wrap_iter_wrap_iter::<u8>(first, last) {
        acc = fast_hash_combine_with_v_10::<usize, u8, u8>(acc, *first.deref());
        __wrap_iter::<*const u8>::inc(&raw mut first);
    }
    acc
}

pub trait FastHashRange: Sized {
    unsafe fn fast_hash_range(first: Self, last: Self) -> usize;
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

impl FastHashRange for *mut EffectHandler {
    #[inline(always)]
    unsafe fn fast_hash_range(first: Self, last: Self) -> usize { fast_hash_range_effect_handler(first, last) }
}

impl FastHashRange for *mut SwitchOpCase {
    #[inline(always)]
    unsafe fn fast_hash_range(first: Self, last: Self) -> usize { fast_hash_range_switch_op_case(first, last) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashVector<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl FastHashVector<ConstVector<OpIndex>> {
    #[inline(always)]
    pub unsafe fn call_op_index(self, v: ConstVector<OpIndex>) -> usize { fast_hash_range_op_index(v.begin(), v.end()) }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashFeedbackCellHandle {
    pub _empty: u8,
}

impl FastHashFeedbackCellHandle {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle<FeedbackCell>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashMap {
    pub _empty: u8,
}

impl FastHashMap {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle<Map>) -> usize { rt::zeroed!(fast_hash<usize>).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashU8<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type FastHashU8_16 = FastHashU8<array<u8, 16>>;

pub type FastHashU8_32 = FastHashU8<array<u8, 32>>;

impl<const N: usize> FastHashU8<array<u8, N>> {
    #[inline(always)]
    pub unsafe fn call(self, v: *const array<u8, N>) -> usize {
        fast_hash_range_str(array::<u8, N>::begin_const(v), array::<u8, N>::end_const(v))
    }
}
