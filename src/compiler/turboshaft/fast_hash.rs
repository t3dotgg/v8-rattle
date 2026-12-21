// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use std::marker::PhantomData;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::optional_2;
use crate::lib::tuple::{
    TupleArray, get_copy_0_2, get_copy_0_tuple, get_copy_1_2, get_copy_1_tuple, get_copy_2_2, get_copy_2_tuple,
    get_copy_3_2, get_copy_array, get_copy_tuple_3, tuple, tuple_0, tuple_1_4, tuple_4, tuple_5, tuple_6,
};
use crate::lib::utility::{
    integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4, integer_sequence_5,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{
    HashValue, HashValueWithFlags, HashValueWithId, HashValueWithTransition, HashValueWithValue, hash,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    TupleArrayType, TupleBinOpRegisterRepresentation, TupleBinOpStructType, TupleLoadOpKindRegisterRepresentation,
    TupleNameRefWeakHomomorphicFixedArrayRef, TupleSimd128LaneMemoryOpMode, TupleStructTypeBool,
    TupleTransitionAndStoreArrayElementOpKind, TupleUsizeNameRef, TupleValueTypeSharedFlagAtomicMemoryOrder,
};
#[cfg(feature = "v8")]
use crate::src::base::flags::CheckMapsFlags;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag, StrongAlias};
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::TrapId;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, FastHashBlockIndex, OpIndex, V, Word32};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind, ComparisonOpKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, EffectHandler, FindOrderedHashEntryOpKind,
    FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind, GenericUnopOpKind, JSStackCheckOpKind,
    LaneKind, LoadOpKind, NewArrayOpKind, NumericKind, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Opcode,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind, SameValueOpMode, SelectOpImplementation, ShiftOpKind,
    Simd128BinopOpKind, Simd128ExtractLaneOpKind, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOpTransformKind, Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind,
    Simd128SplatOpKind, Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind, Simd256BinopOpKind,
    Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind, Simd256TernaryOpKind,
    Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind, StringComparisonOpKind, StringToCaseIntlOpKind,
    StructSetOpKind, SwitchOpCase, TaggedBitcastOpKind, TransitionAndStoreArrayElementOpKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind,
    Word32PairBinopOpKind, Word64AddSub128BinopOpKind, Word64MulWideOpKind, WordBinopDeoptOnOverflowOpKind,
    WordBinopOpKind, WordUnaryOpKind,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
#[cfg(feature = "v8")]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
use crate::src::copies::compiler::turboshaft::fast_hash::{
    FastHashOptional, fast_hash_combine_atomic_memory_order,
    fast_hash_combine_atomic_memory_order_optional_shared_flag, fast_hash_combine_map_map,
    fast_hash_combine_module_type_index_atomic_memory_order_optional, fast_hash_combine_op_index_vector_u32,
    fast_hash_combine_struct_type_check_for_null, fast_hash_combine_trap_id, fast_hash_combine_type,
    fast_hash_range_effect_handler, fast_hash_range_op_index, fast_hash_range_str, fast_hash_range_switch_op_case,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::integer_sequence_6;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::MaybeHandle;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::ObjectConversion;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::utils::utils::BytecodeOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::{ArrayType, StructType};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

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
        T: HashValueWithId,
    {
        rt::zeroed::<hash<T>>().call(v)
    }

    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy>(self, v: U) -> usize
    where
        U: HashValue<V>,
    {
        rt::zeroed::<hash<T>>().call_2::<_, V>(v)
    }

    #[inline]
    pub unsafe fn call_3(self, v: Ptr<T>) -> usize
    where
        T: HashValueWithTransition,
    {
        rt::zeroed::<hash<T>>().call_6(v)
    }

    #[inline]
    pub unsafe fn call_4(self, v: Ptr<T>) -> usize
    where
        Ptr<T>: HashValueWithValue,
    {
        rt::zeroed::<hash<T>>().call_3(v)
    }
}

impl<T: Copy, U: Copy> fast_hash<Flags<T, U>> {
    #[inline]
    pub unsafe fn call_5(self, v: Flags<T, U>) -> usize
    where
        Flags<T, U>: HashValueWithFlags,
    {
        rt::zeroed::<hash<Flags<T, U>>>().call_5(v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> fast_hash<StrongAlias<T, bool>> {
    #[inline]
    pub unsafe fn call_5(self, v: Ptr<StrongAlias<T, bool>>) -> usize {
        rt::zeroed::<hash<StrongAlias<T, bool>>>().call_4::<T, bool>(v)
    }
}

impl fast_hash<u32> {
    #[inline]
    pub unsafe fn call_5(self, v: u32) -> usize { v as usize }
}

rt::forward!(fast_hash<bool> as Call<bool>: call(self, v: bool) -> usize = Self::call);
rt::forward!(fast_hash<u32> as Call<u32>: call(self, v: u32) -> usize = Self::call);
rt::forward!(fast_hash<usize> as Call<usize>: call(self, v: usize) -> usize = Self::call);
rt::forward!(fast_hash<u16> as Call<u16>: call(self, v: u16) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<BytecodeOffset> as Call<BytecodeOffset>: call(self, v: BytecodeOffset) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<LoadOpKind> as Call<LoadOpKind>: call(self, v: LoadOpKind) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<MemoryRepresentation> as Call<MemoryRepresentation>: call(self, v: MemoryRepresentation) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<OpEffects> as Call<OpEffects>: call(self, v: OpEffects) -> usize = Self::call);

impl<T: Copy> Call<Ptr<T>> for fast_hash<Ptr<T>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn call(&self, v: Ptr<T>) -> usize { fast_hash::<Ptr<T>>::call_2::<Ptr<T>, T>(*self, v) }
}

impl Call<CppHeapPointerTagRange> for fast_hash<CppHeapPointerTagRange> {
    #[inline(always)]
    unsafe fn call(&self, v: CppHeapPointerTagRange) -> usize {
        fast_hash::<CppHeapPointerTagRange>::call_2::<CppHeapPointerTagRange, CppHeapPointerTagRange>(*self, v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(fast_hash<ZoneCompactSet<MapRef>> as Call<ZoneCompactSet<MapRef>>: call(self, v: ZoneCompactSet<MapRef>) -> usize = Self::call_2::<ZoneCompactSet<MapRef>, MapRef>);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<NameRef> as Call<Ptr<NameRef>>: call(self, v: Ptr<NameRef>) -> usize = Self::call_2::<Ptr<NameRef>, NameRef>);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WeakHomomorphicFixedArrayRef> as Call<Ptr<WeakHomomorphicFixedArrayRef>>: call(self, v: Ptr<WeakHomomorphicFixedArrayRef>) -> usize = Self::call_2::<Ptr<WeakHomomorphicFixedArrayRef>, WeakHomomorphicFixedArrayRef>);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ModuleTypeIndex> as Call<ModuleTypeIndex>: call(self, v: ModuleTypeIndex) -> usize = Self::call_2::<ModuleTypeIndex, ModuleTypeIndex>);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ValueType> as Call<ValueType>: call(self, v: ValueType) -> usize = Self::call_2::<ValueType, ValueType>);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<i32> as Call<i32>: call(self, v: i32) -> usize = Self::call_i32);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<u8> as Call<u8>: call(self, v: u8) -> usize = Self::call_u8);

impl<T: Copy, U: Copy> Call<Flags<T, U>> for fast_hash<Flags<T, U>>
where
    Flags<T, U>: HashValueWithFlags,
{
    #[inline(always)]
    unsafe fn call(&self, v: Flags<T, U>) -> usize { fast_hash::<Flags<T, U>>::call_5(*self, v) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Call<Ptr<StrongAlias<T, bool>>> for fast_hash<StrongAlias<T, bool>> {
    #[inline(always)]
    unsafe fn call(&self, v: Ptr<StrongAlias<T, bool>>) -> usize { fast_hash::<StrongAlias<T, bool>>::call_5(*self, v) }
}

#[cfg(feature = "v8")]
rt::forward!(fast_hash<AbortReason> as Call<AbortReason>: call(self, v: AbortReason) -> usize = Self::call_abort_reason);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<AllocationAlignment> as Call<AllocationAlignment>: call(self, v: AllocationAlignment) -> usize = Self::call_allocation_alignment);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<AllocationType> as Call<AllocationType>: call(self, v: AllocationType) -> usize = Self::call_allocation_type);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<BranchHint> as Call<BranchHint>: call(self, v: BranchHint) -> usize = Self::call_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertReceiverMode> as Call<ConvertReceiverMode>: call(self, v: ConvertReceiverMode) -> usize = Self::call_convert_receiver_mode);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<CreateArgumentsType> as Call<CreateArgumentsType>: call(self, v: CreateArgumentsType) -> usize = Self::call_create_arguments_type);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ElementsKind> as Call<ElementsKind>: call(self, v: ElementsKind) -> usize = Self::call_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ObjectConversion> as Call<ObjectConversion>: call(self, v: ObjectConversion) -> usize = Self::call_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<RootIndex> as Call<RootIndex>: call(self, v: RootIndex) -> usize = Self::call_root_index);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<CheckForMinusZeroMode> as Call<CheckForMinusZeroMode>: call(self, v: CheckForMinusZeroMode) -> usize = Self::call_check_for_minus_zero_mode);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<CheckForNull> as Call<CheckForNull>: call(self, v: CheckForNull) -> usize = Self::call_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ElementsTransition> as Call<Ptr<ElementsTransition>>: call(self, v: Ptr<ElementsTransition>) -> usize = Self::call_3);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ElementsTransitionWithMultipleSources> as Call<Ptr<ElementsTransitionWithMultipleSources>>: call(self, v: Ptr<ElementsTransitionWithMultipleSources>) -> usize = Self::call_3);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FeedbackSource> as Call<Ptr<FeedbackSource>>: call(self, v: Ptr<FeedbackSource>) -> usize = Self::call_4);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WasmTypeCheckConfig> as Call<Ptr<WasmTypeCheckConfig>>: call(self, v: Ptr<WasmTypeCheckConfig>) -> usize = Self::call_4);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<GrowFastElementsMode> as Call<GrowFastElementsMode>: call(self, v: GrowFastElementsMode) -> usize = Self::call_grow_fast_elements_mode);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<MemoryAccessKind> as Call<MemoryAccessKind>: call(self, v: MemoryAccessKind) -> usize = Self::call_memory_access_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<StackCheckKind> as Call<StackCheckKind>: call(self, v: StackCheckKind) -> usize = Self::call_stack_check_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WriteBarrierKind> as Call<WriteBarrierKind>: call(self, v: WriteBarrierKind) -> usize = Self::call_write_barrier_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ArgumentsLengthOpKind> as Call<ArgumentsLengthOpKind>: call(self, v: ArgumentsLengthOpKind) -> usize = Self::call_arguments_length_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ArraySetOpKind> as Call<ArraySetOpKind>: call(self, v: ArraySetOpKind) -> usize = Self::call_array_set_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<AtomicRMWOpBinOp> as Call<AtomicRMWOpBinOp>: call(self, v: AtomicRMWOpBinOp) -> usize = Self::call_bin_op);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<AtomicWord32PairOpKind> as Call<AtomicWord32PairOpKind>: call(self, v: AtomicWord32PairOpKind) -> usize = Self::call_atomic_word32_pair_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<BigIntBinopOpKind> as Call<BigIntBinopOpKind>: call(self, v: BigIntBinopOpKind) -> usize = Self::call_bigint_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<BigIntComparisonOpKind> as Call<BigIntComparisonOpKind>: call(self, v: BigIntComparisonOpKind) -> usize = Self::call_bigint_comparison_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<BigIntUnaryOpKind> as Call<BigIntUnaryOpKind>: call(self, v: BigIntUnaryOpKind) -> usize = Self::call_bigint_unary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ChangeOpAssumption> as Call<ChangeOpAssumption>: call(self, v: ChangeOpAssumption) -> usize = Self::call_change_op_assumption);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ChangeOpKind> as Call<ChangeOpKind>: call(self, v: ChangeOpKind) -> usize = Self::call_change_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ChangeOrDeoptOpKind> as Call<ChangeOrDeoptOpKind>: call(self, v: ChangeOrDeoptOpKind) -> usize = Self::call_change_or_deopt_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ComparisonOpKind> as Call<ComparisonOpKind>: call(self, v: ComparisonOpKind) -> usize = Self::call_comparison_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertJSPrimitiveToUntaggedOpInputAssumptions> as Call<ConvertJSPrimitiveToUntaggedOpInputAssumptions>: call(self, v: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> usize = Self::call_input_assumptions);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertJSPrimitiveToUntaggedOpUntaggedKind> as Call<ConvertJSPrimitiveToUntaggedOpUntaggedKind>: call(self, v: ConvertJSPrimitiveToUntaggedOpUntaggedKind) -> usize = Self::call_untagged_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> as Call<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>: call(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind) -> usize = Self::call_js_primitive_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind> as Call<ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind>: call(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind) -> usize = Self::call_untagged_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertOpKind> as Call<ConvertOpKind>: call(self, v: ConvertOpKind) -> usize = Self::call_convert_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertUntaggedToJSPrimitiveOpInputInterpretation> as Call<ConvertUntaggedToJSPrimitiveOpInputInterpretation>: call(self, v: ConvertUntaggedToJSPrimitiveOpInputInterpretation) -> usize = Self::call_input_interpretation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind> as Call<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>: call(self, v: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind) -> usize = Self::call_js_primitive_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ConvertWordToSmiOrDeoptOpInputInterpretation> as Call<ConvertWordToSmiOrDeoptOpInputInterpretation>: call(self, v: ConvertWordToSmiOrDeoptOpInputInterpretation) -> usize = Self::call_input_interpretation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<DoubleArrayMinMaxOpKind> as Call<DoubleArrayMinMaxOpKind>: call(self, v: DoubleArrayMinMaxOpKind) -> usize = Self::call_double_array_min_max_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FindOrderedHashEntryOpKind> as Call<FindOrderedHashEntryOpKind>: call(self, v: FindOrderedHashEntryOpKind) -> usize = Self::call_find_ordered_hash_entry_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FloatBinopOpKind> as Call<FloatBinopOpKind>: call(self, v: FloatBinopOpKind) -> usize = Self::call_float_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FloatRepresentation> as Call<FloatRepresentation>: call(self, v: FloatRepresentation) -> usize = Self::call_float_representation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FloatUnaryOpKind> as Call<FloatUnaryOpKind>: call(self, v: FloatUnaryOpKind) -> usize = Self::call_float_unary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<FrameConstantOpKind> as Call<FrameConstantOpKind>: call(self, v: FrameConstantOpKind) -> usize = Self::call_frame_constant_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<GenericBinopOpKind> as Call<GenericBinopOpKind>: call(self, v: GenericBinopOpKind) -> usize = Self::call_generic_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<GenericUnopOpKind> as Call<GenericUnopOpKind>: call(self, v: GenericUnopOpKind) -> usize = Self::call_generic_unop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<JSStackCheckOpKind> as Call<JSStackCheckOpKind>: call(self, v: JSStackCheckOpKind) -> usize = Self::call_js_stack_check_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<NewArrayOpKind> as Call<NewArrayOpKind>: call(self, v: NewArrayOpKind) -> usize = Self::call_new_array_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<NumericKind> as Call<NumericKind>: call(self, v: NumericKind) -> usize = Self::call_numeric_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ObjectIsOpInputAssumptions> as Call<ObjectIsOpInputAssumptions>: call(self, v: ObjectIsOpInputAssumptions) -> usize = Self::call_input_assumptions);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ObjectIsOpKind> as Call<ObjectIsOpKind>: call(self, v: ObjectIsOpKind) -> usize = Self::call_object_is_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Opcode> as Call<Opcode>: call(self, v: Opcode) -> usize = Self::call_opcode);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<OverflowCheckedBinopOpKind> as Call<OverflowCheckedBinopOpKind>: call(self, v: OverflowCheckedBinopOpKind) -> usize = Self::call_overflow_checked_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<OverflowCheckedUnaryOpKind> as Call<OverflowCheckedUnaryOpKind>: call(self, v: OverflowCheckedUnaryOpKind) -> usize = Self::call_overflow_checked_unary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<RegisterRepresentation> as Call<RegisterRepresentation>: call(self, v: RegisterRepresentation) -> usize = Self::call_register_representation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<SameValueOpMode> as Call<SameValueOpMode>: call(self, v: SameValueOpMode) -> usize = Self::call_same_value_op_mode);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<SelectOpImplementation> as Call<SelectOpImplementation>: call(self, v: SelectOpImplementation) -> usize = Self::call_select_op_implementation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<ShiftOpKind> as Call<ShiftOpKind>: call(self, v: ShiftOpKind) -> usize = Self::call_shift_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128BinopOpKind> as Call<Simd128BinopOpKind>: call(self, v: Simd128BinopOpKind) -> usize = Self::call_simd128_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128ExtractLaneOpKind> as Call<Simd128ExtractLaneOpKind>: call(self, v: Simd128ExtractLaneOpKind) -> usize = Self::call_simd128_extract_lane_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<LaneKind> as Call<LaneKind>: call(self, v: LaneKind) -> usize = Self::call_lane_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128LoadPairDeinterleaveOpKind> as Call<Simd128LoadPairDeinterleaveOpKind>: call(self, v: Simd128LoadPairDeinterleaveOpKind) -> usize = Self::call_simd128_load_pair_deinterleave_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128LoadTransformOpTransformKind> as Call<Simd128LoadTransformOpTransformKind>: call(self, v: Simd128LoadTransformOpTransformKind) -> usize = Self::call_transform_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128ReduceOpKind> as Call<Simd128ReduceOpKind>: call(self, v: Simd128ReduceOpKind) -> usize = Self::call_simd128_reduce_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128ReplaceLaneOpKind> as Call<Simd128ReplaceLaneOpKind>: call(self, v: Simd128ReplaceLaneOpKind) -> usize = Self::call_simd128_replace_lane_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128ShiftOpKind> as Call<Simd128ShiftOpKind>: call(self, v: Simd128ShiftOpKind) -> usize = Self::call_simd128_shift_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128SplatOpKind> as Call<Simd128SplatOpKind>: call(self, v: Simd128SplatOpKind) -> usize = Self::call_simd128_splat_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128TernaryOpKind> as Call<Simd128TernaryOpKind>: call(self, v: Simd128TernaryOpKind) -> usize = Self::call_simd128_ternary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128TestOpKind> as Call<Simd128TestOpKind>: call(self, v: Simd128TestOpKind) -> usize = Self::call_simd128_test_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd128UnaryOpKind> as Call<Simd128UnaryOpKind>: call(self, v: Simd128UnaryOpKind) -> usize = Self::call_simd128_unary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256BinopOpKind> as Call<Simd256BinopOpKind>: call(self, v: Simd256BinopOpKind) -> usize = Self::call_simd256_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256LoadTransformOpTransformKind> as Call<Simd256LoadTransformOpTransformKind>: call(self, v: Simd256LoadTransformOpTransformKind) -> usize = Self::call_transform_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256ShiftOpKind> as Call<Simd256ShiftOpKind>: call(self, v: Simd256ShiftOpKind) -> usize = Self::call_simd256_shift_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256SplatOpKind> as Call<Simd256SplatOpKind>: call(self, v: Simd256SplatOpKind) -> usize = Self::call_simd256_splat_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256TernaryOpKind> as Call<Simd256TernaryOpKind>: call(self, v: Simd256TernaryOpKind) -> usize = Self::call_simd256_ternary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256UnaryOpKind> as Call<Simd256UnaryOpKind>: call(self, v: Simd256UnaryOpKind) -> usize = Self::call_simd256_unary_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Simd256UnpackOpKind> as Call<Simd256UnpackOpKind>: call(self, v: Simd256UnpackOpKind) -> usize = Self::call_simd256_unpack_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<StringAtOpKind> as Call<StringAtOpKind>: call(self, v: StringAtOpKind) -> usize = Self::call_string_at_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<StringComparisonOpKind> as Call<StringComparisonOpKind>: call(self, v: StringComparisonOpKind) -> usize = Self::call_string_comparison_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<StringToCaseIntlOpKind> as Call<StringToCaseIntlOpKind>: call(self, v: StringToCaseIntlOpKind) -> usize = Self::call_string_to_case_intl_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<StructSetOpKind> as Call<StructSetOpKind>: call(self, v: StructSetOpKind) -> usize = Self::call_struct_set_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<TaggedBitcastOpKind> as Call<TaggedBitcastOpKind>: call(self, v: TaggedBitcastOpKind) -> usize = Self::call_tagged_bitcast_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<TransitionAndStoreArrayElementOpKind> as Call<TransitionAndStoreArrayElementOpKind>: call(self, v: TransitionAndStoreArrayElementOpKind) -> usize = Self::call_transition_and_store_array_element_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<TruncateJSPrimitiveToUntaggedOpInputAssumptions> as Call<TruncateJSPrimitiveToUntaggedOpInputAssumptions>: call(self, v: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> usize = Self::call_input_assumptions);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<TruncateJSPrimitiveToUntaggedOpUntaggedKind> as Call<TruncateJSPrimitiveToUntaggedOpUntaggedKind>: call(self, v: TruncateJSPrimitiveToUntaggedOpUntaggedKind) -> usize = Self::call_untagged_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<TryChangeOpKind> as Call<TryChangeOpKind>: call(self, v: TryChangeOpKind) -> usize = Self::call_try_change_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<V<Word32>> as Call<V<Word32>>: call(self, v: V<Word32>) -> usize = Self::call_word32);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Word32PairBinopOpKind> as Call<Word32PairBinopOpKind>: call(self, v: Word32PairBinopOpKind) -> usize = Self::call_word32_pair_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Word64AddSub128BinopOpKind> as Call<Word64AddSub128BinopOpKind>: call(self, v: Word64AddSub128BinopOpKind) -> usize = Self::call_word64_add_sub128_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<Word64MulWideOpKind> as Call<Word64MulWideOpKind>: call(self, v: Word64MulWideOpKind) -> usize = Self::call_word64_mul_wide_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WordBinopDeoptOnOverflowOpKind> as Call<WordBinopDeoptOnOverflowOpKind>: call(self, v: WordBinopDeoptOnOverflowOpKind) -> usize = Self::call_word_binop_deopt_on_overflow_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WordBinopOpKind> as Call<WordBinopOpKind>: call(self, v: WordBinopOpKind) -> usize = Self::call_word_binop_op_kind);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WordRepresentation> as Call<WordRepresentation>: call(self, v: WordRepresentation) -> usize = Self::call_word_representation);
#[cfg(feature = "v8")]
rt::forward!(fast_hash<WordUnaryOpKind> as Call<WordUnaryOpKind>: call(self, v: WordUnaryOpKind) -> usize = Self::call_word_unary_op_kind);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashTuple<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "v8")]
pub type FastHashTupleSwitchOpCase = FastHashTuple<tuple<Vector<SwitchOpCase>, Ptr<Block>, BranchHint>>;

#[cfg(feature = "v8")]
pub type FastHashTupleMapRef = FastHashTuple<tuple<ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource>>;

#[cfg(feature = "v8")]
pub type FastHashTupleBinOp = FastHashTuple<tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>>;

#[cfg(feature = "v8")]
pub type FastHashTupleBlock = FastHashTuple<tuple<Ptr<Block>, Ptr<Block>, Vector<EffectHandler>>>;

#[cfg(feature = "v8")]
pub type FastHashTupleChangeOpKind =
    FastHashTuple<tuple_4<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>>;

#[cfg(feature = "v8")]
pub type FastHashTupleJSPrimitiveKindUntaggedKind = FastHashTuple<
    tuple_4<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >,
>;

#[cfg(feature = "v8")]
pub type FastHashTupleJSPrimitiveKindRegisterRepresentation = FastHashTuple<
    tuple_4<
        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        CheckForMinusZeroMode,
    >,
>;

#[cfg(feature = "v8")]
pub type FastHashTupleWordBinopDeoptOnOverflowOpKind =
    FastHashTuple<tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>>;

impl<T: Copy> FastHashTuple<T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_8<U: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, TrapId> + GetBool_2<TrapId, U>,
    {
        self.impl_tuple_2_4::<U>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call<U: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: Get<U, U>,
    {
        self.impl_tuple_0::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn call_tuple<U: Copy, V: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, V> + GetBool_2<V, U>,
    {
        self.impl_tuple_2::<U, V>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_3<U: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<Ptr<U>>,
        Ptr<T>: Get<U, U>,
    {
        self.impl_tuple_0_2::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_6<U: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, i32> + GetBool_2<i32, U>,
    {
        self.impl_tuple_2_3::<U>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_4<U: Copy, V: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, StrongAlias<V, bool>> + GetBool_2<StrongAlias<V, bool>, U>,
    {
        self.impl_tuple_2_2::<U, V>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_10<U: Copy>(self, v: Ptr<T>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetGrowFastElementsMode<U> + GetGrowFastElementsMode_2<U>,
    {
        self.impl_tuple_2_5::<U>(v, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn impl_tuple_2_4<U: Copy>(self, v: Ptr<T>, p2: integer_sequence_2<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, TrapId> + GetBool_2<TrapId, U>,
    {
        fast_hash_combine_with_value_trap_id(
            *<Ptr<T> as GetBool<U, TrapId>>::get(v),
            *<Ptr<T> as GetBool_2<TrapId, U>>::get(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0<U: Copy>(self, v: Ptr<T>, p2: integer_sequence_1) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: Get<U, U>,
    {
        fast_hash_combine_with_value::<U, _>(*<Ptr<T> as Get<U, U>>::get(v))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_2<U: Copy, V: Copy>(self, v: Ptr<T>, p2: integer_sequence_2<usize>) -> usize
    where
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, V> + GetBool_2<V, U>,
    {
        fast_hash_combine_with_value_with_arg::<U, V, _, _>(
            *<Ptr<T> as GetBool<U, V>>::get(v),
            *<Ptr<T> as GetBool_2<V, U>>::get(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0_2<U: Copy>(self, v: Ptr<T>, p2: integer_sequence_1) -> usize
    where
        fast_hash<U>: Call<Ptr<U>>,
        Ptr<T>: Get<U, U>,
    {
        fast_hash_combine_with_value::<U, _>(<Ptr<T> as Get<U, U>>::get(v))
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn impl_tuple_2_3<U: Copy>(self, v: Ptr<T>, p2: integer_sequence_2<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, i32> + GetBool_2<i32, U>,
    {
        fast_hash_combine_with_value_with_arg_2::<U, i32, i32>(
            <Ptr<T> as GetBool<U, i32>>::get(v),
            *<Ptr<T> as GetBool_2<i32, U>>::get(v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn impl_tuple_2_2<U: Copy, V: Copy>(self, v: Ptr<T>, p2: integer_sequence_2<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetBool<U, StrongAlias<V, bool>> + GetBool_2<StrongAlias<V, bool>, U>,
    {
        fast_hash_combine_with_value_with_arg::<U, StrongAlias<V, bool>, U, Ptr<StrongAlias<V, bool>>>(
            *<Ptr<T> as GetBool<U, StrongAlias<V, bool>>>::get(v),
            <Ptr<T> as GetBool_2<StrongAlias<V, bool>, U>>::get(v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn impl_tuple_2_5<U: Copy>(self, v: Ptr<T>, p2: integer_sequence_2<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        Ptr<T>: GetGrowFastElementsMode<U> + GetGrowFastElementsMode_2<U>,
    {
        fast_hash_combine_with_value_with_arg_2::<U, FeedbackSource, Ptr<FeedbackSource>>(
            <Ptr<T> as GetGrowFastElementsMode<U>>::get(v),
            <Ptr<T> as GetGrowFastElementsMode_2<U>>::get(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> FastHashTuple<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: Ptr<tuple_4<T, U, V, W>>) -> usize
    where
        Self: ImplChangeOpKind<T, U, V, W>,
    {
        <Self as ImplChangeOpKind<T, U, V, W>>::impl_(&self, v, rt::zeroed!(integer_sequence_4<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple_4<T, U, V, W>>, p2: integer_sequence_4<usize>) -> usize
    where
        fast_hash<W>: Call<W>,
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        fast_hash_combine_with_value_with_3_args::<T, U, _, W, _, _, _>(
            *get_copy_0_2(v),
            *get_copy_1_2(v),
            *get_copy_2_tuple(v),
            *get_copy_3_2(v),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: Ptr<tuple_6<T, U, V, W, CheckForNull, X>>) -> usize
    where
        Self: ImplStructType<T, U, V, W, X>,
    {
        <Self as ImplStructType<T, U, V, W, X>>::impl_(&self, v, rt::zeroed!(integer_sequence_6))
    }
}

impl<T: Copy, U: Copy> FastHashTuple<tuple<T, T, U>> {
    #[inline]
    pub unsafe fn call_tuple_9(self, v: Ptr<tuple<T, T, U>>) -> usize
    where
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        self.impl_tuple_3_3(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_3_3(self, v: Ptr<tuple<T, T, U>>, p2: integer_sequence_3<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        fast_hash_combine_with_value_with_2_args_4::<_, T, _, _>(
            get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashTuple<tuple<T, U, V>> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: Ptr<tuple<T, U, V>>) -> usize
    where
        Self: ImplI32<T, U, V>,
    {
        <Self as ImplI32<T, U, V>>::impl_(&self, v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline]
    pub unsafe fn call_tuple_5(self, v: Ptr<tuple<T, U, V>>) -> usize
    where
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        self.impl_tuple_3(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple<T, U, V>>, p2: integer_sequence_3<usize>) -> usize
    where
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        fast_hash_combine_with_value_with_2_args::<_, _, V, _>(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_3(self, v: Ptr<tuple<T, U, V>>, p2: integer_sequence_3<usize>) -> usize
    where
        fast_hash<V>: Call<V>,
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        fast_hash_combine_with_value_with_2_args_3::<T, _, V, _, _>(
            *get_copy_0_tuple(v),
            *get_copy_1_tuple(v),
            *get_copy_2_2(v),
        )
    }
}

impl<const N: usize> FastHashTuple<TupleArray<array<u8, N>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_u8(self, v: Ptr<TupleArray<array<u8, N>>>) -> usize {
        self.impl_(v, rt::zeroed!(integer_sequence_1))
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<TupleArray<array<u8, N>>>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_u8(get_copy_array(v))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FastHashTuple<tuple_5<T, U, V, W, X>> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: Ptr<tuple_5<T, U, V, W, X>>) -> usize
    where
        Self: Impl<T, U, V, W, X>,
    {
        <Self as Impl<T, U, V, W, X>>::impl_(&self, v, rt::zeroed!(integer_sequence_5<usize>))
    }
}

impl FastHashTuple<tuple_1_4> {
    #[inline]
    pub unsafe fn call_tuple_2(self, v: Ptr<tuple_1_4>) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_1)) }

    #[inline(always)]
    pub unsafe fn impl_(self, v: Ptr<tuple_1_4>, p2: integer_sequence_1) -> usize {
        fast_hash_combine_with_value_2(*get_copy_tuple_3(v))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FastHashTuple<tuple<T, U, FeedbackSource>> {
    #[inline]
    pub unsafe fn call_tuple_7(self, v: Ptr<tuple<T, U, FeedbackSource>>) -> usize
    where
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        self.impl_tuple_3_2(v, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_3_2(self, v: Ptr<tuple<T, U, FeedbackSource>>, p2: integer_sequence_3<usize>) -> usize
    where
        fast_hash<U>: Call<U>,
        fast_hash<T>: Call<T>,
    {
        fast_hash_combine_with_value_with_2_args::<T, U, FeedbackSource, Ptr<FeedbackSource>>(
            get_copy_0_tuple(v),
            get_copy_1_tuple(v),
            get_copy_2_2(v),
        )
    }
}

pub trait ImplChangeOpKind<T, U, V, W>: Sized {
    unsafe fn impl_(&self, v: Ptr<tuple_4<T, U, V, W>>, p2: integer_sequence_4<usize>) -> usize;
}

#[cfg(feature = "v8")]
pub trait ImplStructType<T, U, V, W, X>: Sized {
    unsafe fn impl_(&self, v: Ptr<tuple_6<T, U, V, W, CheckForNull, X>>, p2: integer_sequence_6) -> usize;
}

pub trait ImplI32<T, U, V>: Sized {
    unsafe fn impl_(&self, v: Ptr<tuple<T, U, V>>, p2: integer_sequence_3<usize>) -> usize;
}

pub trait Impl<T, U, V, W, X>: Sized {
    unsafe fn impl_(&self, v: Ptr<tuple_5<T, U, V, W, X>>, p2: integer_sequence_5<usize>) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<tuple_0> as CallBool<tuple_0, ()>: call(self, v: tuple_0) -> usize = Self::call_tuple_2);

impl<T: Copy, U: Copy> CallBool<Ptr<T>, U> for FastHashTuple<T>
where
    fast_hash<U>: Call<U>,
    Ptr<T>: Get<U, U>,
{
    #[inline(always)]
    unsafe fn call(&self, v: Ptr<T>) -> usize { FastHashTuple::<T>::call::<U>(*self, v) }
}

pub trait Get<T, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetBool<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetGrowFastElementsMode<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetBool_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp1>;
}

#[cfg(feature = "v8")]
pub trait GetGrowFastElementsMode_2<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<FeedbackSource>;
}

#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleArrayType> as ImplChangeOpKind<Ptr<ArrayType>, bool, optional_2<u8>, SharedFlag>: impl_(self, v: Ptr<TupleArrayType>, p2: integer_sequence_4<usize>) -> usize = Self::impl_array_type);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleStructTypeBool> as ImplStructType<Ptr<StructType>, ModuleTypeIndex, i32, bool, optional_2<u8>>: impl_(self, v: Ptr<TupleStructTypeBool>, p2: integer_sequence_6) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<tuple<i32, RegisterRepresentation, Ptr<i8>>> as ImplI32<i32, RegisterRepresentation, Ptr<i8>>: impl_(self, v: Ptr<tuple<i32, RegisterRepresentation, Ptr<i8>>>, p2: integer_sequence_3<usize>) -> usize = Self::impl_);

#[cfg(feature = "v8")]
impl<T: Copy> ImplI32<LoadOpKind, T, i32> for FastHashTuple<tuple<LoadOpKind, T, i32>>
where
    fast_hash<T>: Call<T>,
{
    #[inline(always)]
    unsafe fn impl_(&self, v: Ptr<tuple<LoadOpKind, T, i32>>, p2: integer_sequence_3<usize>) -> usize {
        FastHashTuple::<tuple<LoadOpKind, T, i32>>::impl_(*self, v, p2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleUsizeNameRef> as Impl<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>: impl_(self, v: Ptr<TupleUsizeNameRef>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleNameRefWeakHomomorphicFixedArrayRef> as Impl<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>: impl_(self, v: Ptr<TupleNameRefWeakHomomorphicFixedArrayRef>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleBinOpStructType> as ImplStructType<AtomicRMWOpBinOp, Ptr<StructType>, ModuleTypeIndex, i32, AtomicMemoryOrder>: impl_(self, v: Ptr<TupleBinOpStructType>, p2: integer_sequence_6) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleBinOpRegisterRepresentation> as Impl<AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation>: impl_(self, v: Ptr<TupleBinOpRegisterRepresentation>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleBinOp as ImplChangeOpKind<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>: impl_(self, v: Ptr<tuple_4<AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder>>, p2: integer_sequence_4<usize>) -> usize = Self::impl_bin_op);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleBlock as ImplI32<Ptr<Block>, Ptr<Block>, Vector<EffectHandler>>: impl_(self, v: Ptr<tuple<Ptr<Block>, Ptr<Block>, Vector<EffectHandler>>>, p2: integer_sequence_3<usize>) -> usize = Self::impl_block);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleChangeOpKind as ImplChangeOpKind<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>: impl_(self, v: Ptr<tuple_4<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>>, p2: integer_sequence_4<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleJSPrimitiveKindRegisterRepresentation as ImplChangeOpKind<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>: impl_(self, v: Ptr<tuple_4<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>>, p2: integer_sequence_4<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleJSPrimitiveKindUntaggedKind as ImplChangeOpKind<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>: impl_(self, v: Ptr<tuple_4<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>>, p2: integer_sequence_4<usize>) -> usize = Self::impl_js_primitive_kind);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleLoadOpKindRegisterRepresentation> as Impl<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>: impl_(self, v: Ptr<TupleLoadOpKindRegisterRepresentation>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleSimd128LaneMemoryOpMode> as Impl<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>: impl_(self, v: Ptr<TupleSimd128LaneMemoryOpMode>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleTransitionAndStoreArrayElementOpKind> as ImplI32<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>: impl_(self, v: Ptr<TupleTransitionAndStoreArrayElementOpKind>, p2: integer_sequence_3<usize>) -> usize = Self::impl_transition_and_store_array_element_op_kind);
#[cfg(feature = "v8")]
rt::forward!(FastHashTupleWordBinopDeoptOnOverflowOpKind as ImplChangeOpKind<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>: impl_(self, v: Ptr<tuple_4<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>>, p2: integer_sequence_4<usize>) -> usize = Self::impl_word_binop_deopt_on_overflow_op_kind);
#[cfg(feature = "v8")]
rt::forward!(FastHashTuple<TupleValueTypeSharedFlagAtomicMemoryOrder> as Impl<ValueType, SharedFlag, optional_2<u8>, WriteBarrierKind, ArraySetOpKind>: impl_(self, v: Ptr<TupleValueTypeSharedFlagAtomicMemoryOrder>, p2: integer_sequence_5<usize>) -> usize = Self::impl_);

pub trait Call<T>: Sized {
    unsafe fn call(&self, v: T) -> usize;
}

pub trait CallBool<T, U>: Sized {
    unsafe fn call(&self, v: T) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args_5<T: Copy, Ts0: Copy, Ts1: Copy, U: Copy, V: Copy>(
    v: T,
    vs: U,
    vs_2: V,
) -> usize
where
    U: FastHashCombineBlockIndex<V, Ts0, Ts1>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombineBlockIndex<V, Ts0, Ts1>>::fast_hash_combine(vs, vs_2),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg<T_2: Copy, Ts0: Copy, T: Copy, U: Copy>(v: T, vs: U) -> usize
where
    fast_hash<Ts0>: Call<U>,
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<Ts0, _>(vs),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_2<T: Copy, Ts0: Copy, U: Copy>(v: Ptr<T>, vs: U) -> usize
where
    fast_hash<Ts0>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value::<Ts0, _>(vs),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_trap_id<T: Copy>(v: T, vs: TrapId) -> usize
where
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_trap_id(vs),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value<T_2: Copy, T: Copy>(v: T) -> usize
where
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args_3<T_2: Copy, Ts0: Copy, Ts1: Copy, T: Copy, U: Copy>(
    v: T,
    vs: Ts0,
    vs_2: U,
) -> usize
where
    fast_hash<Ts1>: Call<U>,
    fast_hash<Ts0>: Call<Ts0>,
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<Ts0, Ts1, _, _>(vs, vs_2),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_6_args<
    T: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
    U: Copy,
    V: Copy,
>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: U,
    vs_3: V,
    vs_4: Ptr<Ts3>,
    vs_5: Ts4,
    vs_6: Ts5,
) -> usize
where
    Ptr<Ts0>: FastHashCombineUsizeUsize<U, V, Ptr<Ts3>, Ts4, Ts5, Ts1, Ts2, Ts3>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        <Ptr<Ts0> as FastHashCombineUsizeUsize<U, V, Ptr<Ts3>, Ts4, Ts5, Ts1, Ts2, Ts3>>::fast_hash_combine(
            vs, vs_2, vs_3, vs_4, vs_5, vs_6,
        ),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

pub trait FastHashCombineUsize<Ts0, T, Ts2, Ts3, Ts1>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: Ptr<Ts0>, vs_2: T, vs_3: Ts2, vs_4: Ts3) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args<T: Copy, Ts0: Copy, Ts1: Copy, U: Copy>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: U,
) -> usize
where
    fast_hash<Ts1>: Call<U>,
    fast_hash<Ts0>: Call<Ts0>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_2::<_, Ts1, _>(vs, vs_2),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args_4<T: Copy, Ts0: Copy, Ts1: Copy, U: Copy>(
    v: Ptr<T>,
    vs: U,
    vs_2: Ts1,
) -> usize
where
    fast_hash<Ts1>: Call<Ts1>,
    fast_hash<Ts0>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<Ts0, Ts1, _, _>(vs, vs_2),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_optional<T: Copy, Ts0: Copy, Ts3: Copy, U: Copy>(
    v: T,
    vs: U,
    vs_2: Ptr<optional_2<u8>>,
    vs_3: WriteBarrierKind,
    vs_4: Ts3,
) -> usize
where
    fast_hash<Ts3>: Call<Ts3>,
    fast_hash<Ts0>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_optional_2::<Ts0, _, _>(vs, vs_2, vs_3, vs_4),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order<T: Copy, Ts0: Copy, U: Copy>(
    v: T,
    vs: U,
    vs_2: AtomicMemoryOrder,
) -> usize
where
    fast_hash<Ts0>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_atomic_memory_order_2::<Ts0, _>(vs, vs_2),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_3_args<
    T_2: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    v: T,
    vs: U,
    vs_2: Ts1,
    vs_3: V,
) -> usize
where
    fast_hash<Ts2>: Call<V>,
    fast_hash<Ts1>: Call<Ts1>,
    fast_hash<Ts0>: Call<U>,
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args_3::<Ts0, _, Ts2, _, _>(vs, vs_2, vs_3),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8<const N: usize>(v: Ptr<array<u8, N>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashArray<array<u8, N>>>().call(v))
}

pub trait FastHashCombineBlockIndex<T, T_2, Ts0>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize;
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_write_barrier_kind<Ts1: Copy>(
    v: Ptr<optional_2<u8>>,
    vs: WriteBarrierKind,
    vs_2: Ts1,
) -> usize
where
    fast_hash<Ts1>: Call<Ts1>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg::<WriteBarrierKind, Ts1, WriteBarrierKind, Ts1>(vs, vs_2),
        rt::zeroed!(FastHashOptional).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple<T_2: Copy, T: Copy, U: Copy>(v: T) -> usize
where
    FastHashTuple<T_2>: CallBool<T, U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        <FastHashTuple<T_2> as CallBool<T, U>>::call(&rt::zeroed::<FastHashTuple<T_2>>(), v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_10<T: Copy, U: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<U>: Call<U>,
    Ptr<T>: GetBool<U, TrapId> + GetBool_2<TrapId, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_8::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple<T: Copy, U: Copy, V: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<V>: Call<V>,
    fast_hash<U>: Call<U>,
    Ptr<T>: GetBool<U, V> + GetBool_2<V, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple::<U, V>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: Ptr<tuple_4<T, U, V, W>>,
) -> usize
where
    FastHashTuple<tuple_4<T, U, V, W>>: ImplChangeOpKind<T, U, V, W>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple_4<T, U, V, W>>>().call_tuple_2(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_11<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<tuple_6<T, U, V, W, CheckForNull, X>>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed::<FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>>().call_tuple_2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_12<T: Copy, U: Copy>(v: Ptr<tuple<T, T, U>>) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, T, U>>>().call_tuple_9(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_5<T: Copy, U: Copy, V: Copy>(v: Ptr<tuple<T, U, V>>) -> usize
where
    FastHashTuple<tuple<T, U, V>>: ImplI32<T, U, V>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, U, V>>>().call_tuple_2(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_tuple_u8<const N: usize>(v: Ptr<TupleArray<array<u8, N>>>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<TupleArray<array<u8, N>>>>().call_u8(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<tuple_5<T, U, V, W, X>>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: Impl<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed::<FastHashTuple<tuple_5<T, U, V, W, X>>>().call_tuple_2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_4<T: Copy, U: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<U>: Call<Ptr<U>>,
    Ptr<T>: Get<U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_3::<U>(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_8<T: Copy, U: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<U>: Call<U>,
    Ptr<T>: GetBool<U, i32> + GetBool_2<i32, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_6::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_13(v: Ptr<tuple_1_4>) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(FastHashTuple<tuple_1_4>).call_tuple_2(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_6<T: Copy, U: Copy, V: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<U>: Call<U>,
    Ptr<T>: GetBool<U, StrongAlias<V, bool>> + GetBool_2<StrongAlias<V, bool>, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_4::<U, V>(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_9<T: Copy, U: Copy>(v: Ptr<tuple<T, U, FeedbackSource>>) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine(),
        rt::zeroed::<FastHashTuple<tuple<T, U, FeedbackSource>>>().call_tuple_7(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_14<T: Copy, U: Copy>(v: Ptr<T>) -> usize
where
    fast_hash<U>: Call<U>,
    Ptr<T>: GetGrowFastElementsMode<U> + GetGrowFastElementsMode_2<U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_10::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_tuple_7<T: Copy, U: Copy, V: Copy>(v: Ptr<tuple<T, U, V>>) -> usize
where
    fast_hash<V>: Call<V>,
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<tuple<T, U, V>>>().call_tuple_5(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_5_args<
    T: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    U: Copy,
>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: Ptr<Ts1>,
    vs_3: U,
    vs_4: Ts3,
    vs_5: Ts4,
) -> usize
where
    Ptr<Ts0>: FastHashCombineUsize<Ts1, U, Ts3, Ts4, Ts2>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        <Ptr<Ts0> as FastHashCombineUsize<Ts1, U, Ts3, Ts4, Ts2>>::fast_hash_combine(vs, vs_2, vs_3, vs_4, vs_5),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

pub trait FastHashCombineUsizeUsize<T, U, V, Ts3, Ts4, Ts0, Ts1, Ts2>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T, vs_2: U, vs_3: V, vs_4: Ts3, vs_5: Ts4) -> usize;
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_4_args<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: Ptr<Ts1>,
    vs_3: Ts2,
    vs_4: Ts3,
) -> usize
where
    fast_hash<Ts3>: Call<Ts3>,
    fast_hash<Ts2>: Call<Ts2>,
    fast_hash<Ts1>: Call<Ts1>,
    fast_hash<Ts0>: Call<Ts0>,
    T: HashValueWithId,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_3_args_2::<_, _, Ts2, _, _>(vs, vs_2, vs_3, vs_4),
        rt::zeroed::<fast_hash<T>>().call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_3_args_2<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, U: Copy>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: U,
    vs_3: Ts2,
) -> usize
where
    fast_hash<Ts2>: Call<Ts2>,
    fast_hash<Ts1>: Call<U>,
    fast_hash<Ts0>: Call<Ts0>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args_4::<_, Ts1, _, _>(vs, vs_2, vs_3),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_optional_2<T_2: Copy, Ts2: Copy, T: Copy>(
    v: T,
    vs: Ptr<optional_2<u8>>,
    vs_2: WriteBarrierKind,
    vs_3: Ts2,
) -> usize
where
    fast_hash<Ts2>: Call<Ts2>,
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_write_barrier_kind(vs, vs_2, vs_3),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_atomic_memory_order_2<T_2: Copy, T: Copy>(
    v: T,
    vs: AtomicMemoryOrder,
) -> usize
where
    fast_hash<T_2>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_atomic_memory_order(vs),
        <fast_hash<T_2> as Call<T>>::call(&rt::zeroed::<fast_hash<T_2>>(), v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index<Ts0: Copy, T: Copy, U: Copy>(v: Vector<OpIndex>, vs: T) -> usize
where
    FastHashTuple<Ts0>: CallBool<T, U>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple::<Ts0, _, U>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

pub trait FastHashCombine<T, T_2, Ts0, U>: Sized {
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize;
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_13<Ts0: Copy, T: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetBool<T, TrapId> + GetBool_2<TrapId, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_10::<_, T>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_2<Ts0: Copy, T: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: Get<T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple::<Ts0, _, T>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_5<Ts0: Copy, T: Copy, U: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetBool<T, U> + GetBool_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple::<_, T, U>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_9<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple_4<T, U, V, W>>,
) -> usize
where
    FastHashTuple<tuple_4<T, U, V, W>>: ImplChangeOpKind<T, U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_2(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_14<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple_6<T, U, V, W, CheckForNull, X>>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_11(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_15<T: Copy, U: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple<T, T, U>>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_12(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_3<T: Copy, U: Copy, V: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple<T, U, V>>,
) -> usize
where
    FastHashTuple<tuple<T, U, V>>: ImplI32<T, U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_5(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_u8_tuple_op_index<const N: usize>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<TupleArray<array<u8, N>>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_tuple_u8(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_6<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple_5<T, U, V, W, X>>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: Impl<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_3(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index<Ts0: Copy, T: Copy, U: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetBool<T, U> + GetBool_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple::<_, T, U>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_10<Ts0: Copy, T: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetBool<T, i32> + GetBool_2<i32, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_8::<_, T>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_16(v: Vector<OpIndex>, vs: Ptr<tuple_1_4>) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_13(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_4<Ts0: Copy, T: Copy, U: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetBool<T, StrongAlias<U, bool>> + GetBool_2<StrongAlias<U, bool>, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_6::<_, T, U>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_11<T: Copy, U: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<tuple<T, U, FeedbackSource>>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_9(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_7<Ts0: Copy, T: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<Ptr<T>>,
    Ptr<Ts0>: Get<T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_4::<_, T>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_17<Ts0: Copy, T: Copy>(
    v: Ptr<Vector<OpIndex>>,
    vs: Ptr<Ts0>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: GetGrowFastElementsMode<T> + GetGrowFastElementsMode_2<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_14::<_, T>(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_18<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<tuple_5<T, U, V, W, X>>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: Impl<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_3(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_12<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<tuple_4<T, U, V, W>>,
) -> usize
where
    FastHashTuple<tuple_4<T, U, V, W>>: ImplChangeOpKind<T, U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_2(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_tuple_op_index_8<T: Copy, U: Copy, V: Copy>(
    v: Vector<OpIndex>,
    vs: Ptr<tuple<T, U, V>>,
) -> usize
where
    fast_hash<V>: Call<V>,
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_tuple_7(vs),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_block_index<Ts1: Copy>(
    v: Vector<OpIndex>,
    vs: BlockIndex,
    vs_2: Ts1,
) -> usize
where
    fast_hash<Ts1>: Call<Ts1>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_arg_block_index(vs, vs_2),
        rt::zeroed!(FastHashVector<Vector<OpIndex>>).call(v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_vector_vector<T: Copy>(v: Vector<T>) -> usize
where
    Ptr<T>: FastHashRange,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashVector<Vector<T>>>().call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_2(v: u32) -> usize {
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed!(fast_hash<u32>).call_5(v))
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_vector<T: Copy, U: Copy>(v: Ptr<T>, vs: Vector<U>) -> usize
where
    Ptr<U>: FastHashRange,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_vector_vector(vs),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_arg_block_index<Ts0: Copy>(v: BlockIndex, vs: Ts0) -> usize
where
    fast_hash<Ts0>: Call<Ts0>,
{
    fast_hash_combine_with_acc(fast_hash_combine_with_value::<Ts0, _>(vs), rt::zeroed!(FastHashBlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_3_args_3<T: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, U: Copy>(
    v: Ptr<T>,
    vs: Ptr<Ts0>,
    vs_2: Ptr<Ts1>,
    vs_3: U,
) -> usize
where
    fast_hash<Ts2>: Call<U>,
    fast_hash<Ts1>: Call<Ts1>,
    fast_hash<Ts0>: Call<Ts0>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_with_2_args::<_, _, Ts2, _>(vs, vs_2, vs_3),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_with_2_args_2<T: Copy, Ts0: Copy, Ts1: Copy, U: Copy, V: Copy, W: Copy>(
    v: Ptr<T>,
    vs: U,
    vs_2: V,
) -> usize
where
    U: FastHashCombine<V, Ts0, Ts1, W>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        <U as FastHashCombine<V, Ts0, Ts1, W>>::fast_hash_combine(vs, vs_2),
        <fast_hash<T> as Call<T>>::call(&rt::zeroed::<fast_hash<T>>(), *v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_12<Ts1: Copy, T: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetBool<T, TrapId> + GetBool_2<TrapId, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_13::<_, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_4<Ts1: Copy, T: Copy, U: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetBool<T, U> + GetBool_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_5::<_, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_8<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple_4<T, U, V, W>>,
) -> usize
where
    FastHashTuple<tuple_4<T, U, V, W>>: ImplChangeOpKind<T, U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_9(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_13<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple_6<T, U, V, W, CheckForNull, X>>,
) -> usize
where
    FastHashTuple<tuple_6<T, U, V, W, CheckForNull, X>>: ImplStructType<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_14(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_14<T: Copy, U: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple<T, T, U>>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_15(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_2<T: Copy, U: Copy, V: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple<T, U, V>>,
) -> usize
where
    FastHashTuple<tuple<T, U, V>>: ImplI32<T, U, V>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_3(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_u8<const N: usize>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<TupleArray<array<u8, N>>>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_u8_tuple_op_index(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple_5<T, U, V, W, X>>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: Impl<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_6(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple<Ts1: Copy, T: Copy, U: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetBool<T, U> + GetBool_2<U, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index::<_, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_9<Ts1: Copy, T: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetBool<T, i32> + GetBool_2<i32, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_10::<_, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_15(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple_1_4>,
) -> usize {
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_16(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_3<Ts1: Copy, T: Copy, U: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetBool<T, StrongAlias<U, bool>> + GetBool_2<StrongAlias<U, bool>, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_4::<_, T, U>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_10<T: Copy, U: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<tuple<T, U, FeedbackSource>>,
) -> usize
where
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_11(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_6<Ts1: Copy, T: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<T>: Call<Ptr<T>>,
    Ptr<Ts1>: Get<T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_7::<_, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_16<Ts1: Copy, T: Copy>(
    v: Ptr<Opcode>,
    vs: Ptr<Vector<OpIndex>>,
    vs_2: Ptr<Ts1>,
) -> usize
where
    fast_hash<T>: Call<T>,
    Ptr<Ts1>: GetGrowFastElementsMode<T> + GetGrowFastElementsMode_2<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_17::<_, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_17<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple_5<T, U, V, W, X>>,
) -> usize
where
    FastHashTuple<tuple_5<T, U, V, W, X>>: Impl<T, U, V, W, X>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_18(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_11<T: Copy, U: Copy, V: Copy, W: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple_4<T, U, V, W>>,
) -> usize
where
    FastHashTuple<tuple_4<T, U, V, W>>: ImplChangeOpKind<T, U, V, W>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_12(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_tuple_7<T: Copy, U: Copy, V: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: Ptr<tuple<T, U, V>>,
) -> usize
where
    fast_hash<V>: Call<V>,
    fast_hash<U>: Call<U>,
    fast_hash<T>: Call<T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_tuple_op_index_8(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn fast_hash_combine_with_value_op_index_block_index<Ts2: Copy>(
    v: Ptr<Opcode>,
    vs: Vector<OpIndex>,
    vs_2: BlockIndex,
    vs_3: Ts2,
) -> usize
where
    fast_hash<Ts2>: Call<Ts2>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_value_block_index(vs, vs_2, vs_3),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<StructType>> as FastHashCombineUsize<ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder, i32>: fast_hash_combine(v: Self, vs: Ptr<ModuleTypeIndex>, vs_2: i32, vs_3: CheckForNull, vs_4: AtomicMemoryOrder) -> usize = fast_hash_combine_struct_type_check_for_null);
#[cfg(feature = "v8")]
rt::forward!(Ptr<optional_2<u8>> as FastHashCombineBlockIndex<Ptr<SharedFlag>, optional_2<u8>, SharedFlag>: fast_hash_combine(v: Self, vs: Ptr<SharedFlag>) -> usize = fast_hash_combine_atomic_memory_order_optional_shared_flag);

impl<Ts0: Copy, Ts1: Copy, U: Copy, Ts3: Copy, Ts4: Copy, Ts2: Copy, T: Copy>
    FastHashCombineUsizeUsize<Ptr<Ts0>, Ptr<Ts1>, U, Ts3, Ts4, Ts0, Ts1, Ts2> for Ptr<T>
where
    Ptr<Ts0>: FastHashCombineUsize<Ts1, U, Ts3, Ts4, Ts2>,
    fast_hash<T>: Call<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ptr<Ts0>, vs_2: Ptr<Ts1>, vs_3: U, vs_4: Ts3, vs_5: Ts4) -> usize {
        fast_hash_combine_with_value_with_5_args::<T, Ts0, Ts1, Ts2, Ts3, Ts4, U>(v, vs, vs_2, vs_3, vs_4, vs_5)
    }
}

impl<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, T: Copy> FastHashCombineUsize<Ts0, Ptr<Ts1>, Ts2, Ts3, Ts1> for Ptr<T>
where
    fast_hash<Ts3>: Call<Ts3>,
    fast_hash<Ts2>: Call<Ts2>,
    fast_hash<Ts1>: Call<Ts1>,
    fast_hash<Ts0>: Call<Ts0>,
    T: HashValueWithId,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ptr<Ts0>, vs_2: Ptr<Ts1>, vs_3: Ts2, vs_4: Ts3) -> usize {
        fast_hash_combine_with_value_with_4_args::<T, Ts0, Ts1, Ts2, Ts3>(v, vs, vs_2, vs_3, vs_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, Ts0: Copy, U: Copy> FastHashCombine<T, Vector<OpIndex>, Ts0, U> for Vector<OpIndex>
where
    FastHashTuple<Ts0>: CallBool<T, U>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: T) -> usize { fast_hash_combine_with_value_op_index::<Ts0, T, U>(v, vs) }
}

#[cfg(feature = "v8")]
impl<Ts0: Copy, T: Copy> FastHashCombine<Ptr<Ts0>, Vector<OpIndex>, Ts0, T> for Ptr<Vector<OpIndex>>
where
    fast_hash<T>: Call<T>,
    Ptr<Ts0>: Get<T, T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ptr<Ts0>) -> usize {
        fast_hash_combine_with_value_tuple_op_index_2::<Ts0, T>(v, vs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Vector<OpIndex>> as FastHashCombine<u32, Vector<OpIndex>, u32, ()>: fast_hash_combine(v: Self, vs: u32) -> usize = fast_hash_combine_op_index_vector_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaybeHandle<Map>> as FastHashCombine<MaybeHandle<Map>, MaybeHandle<Map>, MaybeHandle<Map>, ()>: fast_hash_combine(v: Self, vs: MaybeHandle<Map>) -> usize = fast_hash_combine_map_map);

#[cfg(feature = "v8")]
impl<Ts0: Copy> FastHashCombineBlockIndex<Ts0, BlockIndex, Ts0> for BlockIndex
where
    fast_hash<Ts0>: Call<Ts0>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(v: Self, vs: Ts0) -> usize {
        fast_hash_combine_with_value_with_arg_block_index::<Ts0>(v, vs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Type> as FastHashCombineBlockIndex<bool, Type, bool>: fast_hash_combine(v: Self, vs: bool) -> usize = fast_hash_combine_type);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ModuleTypeIndex> as FastHashCombineUsizeUsize<i32, CheckForNull, Ptr<optional_2<u8>>, WriteBarrierKind, StructSetOpKind, i32, CheckForNull, optional_2<u8>>: fast_hash_combine(v: Self, vs: i32, vs_2: CheckForNull, vs_3: Ptr<optional_2<u8>>, vs_4: WriteBarrierKind, vs_5: StructSetOpKind) -> usize = fast_hash_combine_module_type_index_atomic_memory_order_optional);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as FastHashRange: fast_hash_range(first: Self, last: Self) -> usize = fast_hash_range_op_index);
#[cfg(feature = "v8")]
rt::forward!(Ptr<EffectHandler> as FastHashRange: fast_hash_range(first: Self, last: Self) -> usize = fast_hash_range_effect_handler);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as FastHashRange: fast_hash_range(first: Self, last: Self) -> usize = fast_hash_range_switch_op_case);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashVector<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> FastHashVector<Vector<T>> {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector<T>) -> usize
    where
        Ptr<T>: FastHashRange,
    {
        <Ptr<T> as FastHashRange>::fast_hash_range(v.begin(), v.end())
    }
}

pub trait FastHashRange: Sized {
    unsafe fn fast_hash_range(first: Self, last: Self) -> usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashArray<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<const N: usize> FastHashArray<array<u8, N>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(self, v: Ptr<array<u8, N>>) -> usize { fast_hash_range_str(v.begin(), v.end()) }
}
