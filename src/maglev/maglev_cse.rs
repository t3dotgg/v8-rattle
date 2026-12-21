// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-cse.h

use std::marker::PhantomData;
use crate::lib::array::{array, array_0_2};
use crate::lib::tuple::{apply, apply_4, apply_move, apply_move_check_type, tuple_1_4};
use crate::lib::utility::swap_mut;
use crate::src::base::hashing::{HashValue, HashValueWithId, hash_value_i32, hash_value_usize, hash_value_value};
use crate::src::common::globals::TypedArrayAccessMode;
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, OptionalMapRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::base::hashing::hash_value_value_opcode;
use crate::src::copies::lib::tuple::{
    TupleBool, TupleCheckType, TupleDeoptimizeReason, TupleFloat64RoundKind, TupleIeee754Function,
    TupleIeee754Function_2, TupleLiteralFlag, TupleNameRef, TupleNumberConversionMode, TupleObjectConversion,
    TupleOperation, TupleStringEqualInputMode,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_reducer;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertInt32, AssertPeeled, BigIntBinaryOperation, BigIntCompare,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckDetectableCallable, CheckDynamicValue, CheckFloat64SameValue,
    CheckInstanceType, CheckInt32Condition, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckNumber,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckValue,
    CheckValueEqualsInt32, CheckValueEqualsString, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedObjectToIndex, Float64Compare, Float64Ieee754Binary,
    Float64Ieee754BinaryIeee754Function, Float64Ieee754Unary, Float64Ieee754UnaryIeee754Function, Float64Round,
    Float64RoundKind, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToTagged, HoleyFloat64ToTagged, Int32Compare,
    Int32ToBoolean, Int32ToNumber, IntPtrToBoolean, IsArrayLength, LoadType, NodeBase, NumberConversionMode, Opcode,
    PropertyKey, StringEqual, StringEqualInputMode, TestTypeOf, TestUndetectable, ThrowReferenceErrorIfTdzHole,
    ToBoolean, ToBooleanLogicalNot, TruncateCheckedNumberOrOddballToInt32, TruncateUnsafeNumberOrOddballToInt32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, ValueNode, is_constant_node,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn fast_hash_combine_with_usize(seed: usize, h: usize) -> usize {
    // Implementation from boost. Good enough for GVN.
    h.wrapping_add(0x9e3779b9).wrapping_add(seed << 6).wrapping_add(seed >> 2)
}

pub unsafe fn gvn_hash_value<T_2: Copy, T: Copy>(in_: T) -> usize
where
    T: HashValue<T_2>,
{
    <T as HashValue<T_2>>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_2<T: Copy>(in_: T) -> usize
where
    T: HashValueWithId,
{
    <T as HashValueWithId>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_i32(in_: i32) -> usize { hash_value_i32(in_) }

#[inline]
pub unsafe fn gvn_hash_value_map_ref(map: Ptr<MapRef>) -> usize { map.hash_value() }

#[inline]
pub unsafe fn gvn_hash_value_register(reg: Register) -> usize { hash_value_i32(reg.index()) }

#[inline]
pub unsafe fn gvn_hash_value_property_key(key: PropertyKey) -> usize { hash_value_usize(key.data()) }

pub unsafe fn gvn_hash_value_map_ref_zone_compact_set(vector: Ptr<ZoneCompactSet<MapRef>>) -> usize {
    let mut hash = hash_value_usize(vector.size());
    let begin = vector.begin();
    let end = vector.end();
    while begin.ne(end) {
        let e = begin.deref();
        hash = fast_hash_combine_with_usize(hash, gvn_hash_value_map_ref(e.p()));
        begin.inc();
    }
    hash
}

pub unsafe fn fast_hash_combine_usize(seed: usize) -> usize {
    let hash = seed;
    hash
}

pub unsafe fn fast_hash_combine_with_arg<T: Copy>(seed: usize, args: Ptr<T>) -> usize
where
    T: HashValue<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<T, _>(*args));
    hash
}

pub unsafe fn fast_hash_combine_with_arg_bool(seed: usize, args: Ptr<bool>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args));
    hash
}

pub unsafe fn fast_hash_combine_with_2_args_3<T: Copy>(seed: usize, args: Ptr<i32>, args_2: Ptr<T>) -> usize
where
    T: HashValue<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<T, _>(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_with_2_args<T: Copy, U: Copy>(seed: usize, args: Ptr<T>, args_2: Ptr<U>) -> usize
where
    T: HashValue<T>,
    U: HashValue<U>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<T, _>(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<U, _>(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_with_arg_map_ref(seed: usize, args: Ptr<ZoneCompactSet<MapRef>>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_map_ref_zone_compact_set(args));
    hash
}

pub unsafe fn fast_hash_combine_with_2_args_2<T: Copy, U: Copy>(seed: usize, args: Ptr<T>, args_2: Ptr<U>) -> usize
where
    Ptr<T>: HashValue<T>,
    U: HashValue<U>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<T, _>(args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<U, _>(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_with_arg_2(seed: usize, args: Ptr<NameRef>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(args));
    hash
}

pub unsafe fn fast_hash_combine_with_3_args(
    seed: usize,
    args: Ptr<CheckType>,
    args_2: Ptr<InstanceType>,
    args_3: Ptr<InstanceType>,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_3));
    hash
}

pub unsafe fn fast_hash_combine(
    seed: usize,
    args: Ptr<i32>,
    args_2: Ptr<NodeType>,
    args_3: Ptr<PropertyConstness>,
    args_4: Ptr<PropertyKey>,
    args_5: Ptr<IsArrayLength>,
    args_6: Ptr<OptionalMapRef>,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_property_key(*args_4));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_5));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_6));
    hash
}

pub unsafe fn fast_hash_combine_with_arg_3(seed: usize, args: Ptr<i32>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash
}

pub unsafe fn fast_hash_combine_u32(
    seed: usize,
    args: Ptr<u32>,
    args_2: Ptr<NodeType>,
    args_3: Ptr<PropertyConstness>,
    args_4: Ptr<PropertyKey>,
    args_5: Ptr<IsArrayLength>,
    args_6: Ptr<OptionalMapRef>,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_property_key(*args_4));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_5));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_6));
    hash
}

pub unsafe fn fast_hash_combine_name_ref(
    seed: usize,
    args: Ptr<NameRef>,
    args_2: Ptr<WeakHomomorphicFixedArrayRef>,
    args_3: Ptr<i32>,
    args_4: Ptr<CheckType>,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_4));
    hash
}

pub unsafe fn fast_hash_combine_with_2_args_4(seed: usize, args: Ptr<Register>, args_2: Ptr<NodeType>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_register(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

impl<T: Copy> FastHashCombine<Operation, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<Operation>) -> Self {
        fast_hash_combine_with_arg::<Operation>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<DeoptimizeReason, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<DeoptimizeReason>) -> Self {
        fast_hash_combine_with_arg::<DeoptimizeReason>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<u32, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<u32>) -> Self { fast_hash_combine_with_arg::<u32>(seed, args) }
}

impl<T: Copy> FastHashCombine<ObjectConversion, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<ObjectConversion>) -> Self {
        fast_hash_combine_with_arg::<ObjectConversion>(seed, args)
    }
}

rt::forward!(usize as FastHashCombine<LiteralFlag, Ptr<LiteralFlag>>: fast_hash_combine(seed: Self, args: Ptr<LiteralFlag>) -> Self = fast_hash_combine_with_arg::<LiteralFlag>);

impl<T: Copy> FastHashCombine<CheckType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<CheckType>) -> Self {
        fast_hash_combine_with_arg::<CheckType>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<Float64Ieee754BinaryIeee754Function, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<Float64Ieee754BinaryIeee754Function>) -> Self {
        fast_hash_combine_with_arg::<Float64Ieee754BinaryIeee754Function>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<Float64Ieee754UnaryIeee754Function, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<Float64Ieee754UnaryIeee754Function>) -> Self {
        fast_hash_combine_with_arg::<Float64Ieee754UnaryIeee754Function>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<Float64RoundKind, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<Float64RoundKind>) -> Self {
        fast_hash_combine_with_arg::<Float64RoundKind>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<NumberConversionMode, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<NumberConversionMode>) -> Self {
        fast_hash_combine_with_arg::<NumberConversionMode>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<StringEqualInputMode, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<StringEqualInputMode>) -> Self {
        fast_hash_combine_with_arg::<StringEqualInputMode>(seed, args)
    }
}

rt::forward!(usize as FastHashCombine<ElementsKind, Ptr<ElementsKind>>: fast_hash_combine(seed: Self, args: Ptr<ElementsKind>) -> Self = fast_hash_combine_with_arg::<ElementsKind>);
rt::forward!(usize as FastHashCombine<TypedArrayAccessMode, TypedArrayAccessMode>: fast_hash_combine(seed: Self, args: Ptr<TypedArrayAccessMode>) -> Self = fast_hash_combine_with_arg::<TypedArrayAccessMode>);
rt::forward!(usize as FastHashCombine<BuiltinStringPrototypeCharCodeOrCodePointAtMode, BuiltinStringPrototypeCharCodeOrCodePointAtMode>: fast_hash_combine(seed: Self, args: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode>) -> Self = fast_hash_combine_with_arg::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>);

impl<T: Copy> FastHashCombine<LoadType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<LoadType>) -> Self {
        fast_hash_combine_with_arg::<LoadType>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<bool, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<bool>) -> Self { fast_hash_combine_with_arg_bool(seed, args) }
}

impl<T: Copy, U: Copy> FastHashCombineFloat64<i32, T, Ptr<i32>, U> for usize
where
    T: HashValue<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<i32>, args_2: Ptr<T>) -> Self {
        fast_hash_combine_with_2_args_3::<T>(seed, args, args_2)
    }
}

impl FastHashCombineFloat64<Float64, DeoptimizeReason, Ptr<Float64>, Ptr<DeoptimizeReason>> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<Float64>, args_2: Ptr<DeoptimizeReason>) -> Self {
        fast_hash_combine_with_2_args::<Float64, DeoptimizeReason>(seed, args, args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashCombineFloat64<AssertCondition, T, U, V> for usize
where
    T: HashValue<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<AssertCondition>, args_2: Ptr<T>) -> Self {
        fast_hash_combine_with_2_args::<AssertCondition, T>(seed, args, args_2)
    }
}

impl<T: Copy> FastHashCombine<ZoneCompactSet<MapRef>, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<ZoneCompactSet<MapRef>>) -> Self {
        fast_hash_combine_with_arg_map_ref(seed, args)
    }
}

impl<T: Copy, U: Copy> FastHashCombineFloat64<HeapObjectRef, DeoptimizeReason, T, U> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<HeapObjectRef>, args_2: Ptr<DeoptimizeReason>) -> Self {
        fast_hash_combine_with_2_args_2::<HeapObjectRef, DeoptimizeReason>(seed, args, args_2)
    }
}

impl FastHashCombineFloat64<InternalizedStringRef, DeoptimizeReason, Ptr<InternalizedStringRef>, Ptr<DeoptimizeReason>>
    for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<InternalizedStringRef>, args_2: Ptr<DeoptimizeReason>) -> Self {
        fast_hash_combine_with_2_args_2::<InternalizedStringRef, DeoptimizeReason>(seed, args, args_2)
    }
}

rt::forward!(usize as FastHashCombineFloat64<JSTypedArrayRef, ElementsKind, Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>: fast_hash_combine(seed: Self, args: Ptr<JSTypedArrayRef>, args_2: Ptr<ElementsKind>) -> Self = fast_hash_combine_with_2_args_2::<JSTypedArrayRef, ElementsKind>);

impl FastHashCombine<NameRef, Ptr<NameRef>> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<NameRef>) -> Self { fast_hash_combine_with_arg_2(seed, args) }
}

impl<T: Copy>
    maglev_reducer::FastHashCombine<i32, T, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>
    for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        seed: Self,
        args: Ptr<i32>,
        args_2: Ptr<NodeType>,
        args_3: Ptr<PropertyConstness>,
        args_4: Ptr<PropertyKey>,
        args_5: Ptr<IsArrayLength>,
        args_6: Ptr<OptionalMapRef>,
    ) -> Self {
        fast_hash_combine(seed, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<T: Copy> FastHashCombine<i32, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: Ptr<i32>) -> Self { fast_hash_combine_with_arg_3(seed, args) }
}

rt::forward!(usize as maglev_reducer::FastHashCombine<u32, Ptr<u32>, Ptr<NodeType>, Ptr<PropertyConstness>, Ptr<PropertyKey>, Ptr<IsArrayLength>, Ptr<OptionalMapRef>>: fast_hash_combine(seed: Self, args: Ptr<u32>, args_2: Ptr<NodeType>, args_3: Ptr<PropertyConstness>, args_4: Ptr<PropertyKey>, args_5: Ptr<IsArrayLength>, args_6: Ptr<OptionalMapRef>) -> Self = fast_hash_combine_u32);

pub unsafe fn fast_hash_combine_with_inputs_0(seed: usize, inputs: Ptr<array_0_2<Ptr<ValueNode>>>) -> usize {
    let mut hash = seed;
    for inp in rt::each(inputs.begin().__i, inputs.end().__i) {
        hash = fast_hash_combine_with_usize(hash, hash_value_value(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_with_inputs<const INPUT_COUNT: usize>(
    seed: usize,
    inputs: Ptr<array<Ptr<ValueNode>, INPUT_COUNT>>,
) -> usize {
    let mut hash = seed;
    for inp in rt::each(inputs.begin_mut().__i, inputs.end_mut().__i) {
        hash = fast_hash_combine_with_usize(hash, hash_value_value(*inp));
    }
    hash
}

rt::forward!(usize as FastHashCombineWithInputs<array_0_2<Ptr<ValueNode>>, 0>: fast_hash_combine(seed: Self, inputs: Ptr<array_0_2<Ptr<ValueNode>>>) -> Self = fast_hash_combine_with_inputs_0);

impl<const INPUT_COUNT: usize> FastHashCombineWithInputs<array<Ptr<ValueNode>, INPUT_COUNT>, INPUT_COUNT> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, inputs: Ptr<array<Ptr<ValueNode>, INPUT_COUNT>>) -> Self {
        fast_hash_combine_with_inputs::<INPUT_COUNT>(seed, inputs)
    }
}

/// Canonicalizes the input order of a commutative node so that `a op b` and
/// `b op a` hash and compare equal. A no-op for non-commutative nodes.
pub unsafe fn canonicalize_commutative(inputs: Ptr<array<Ptr<ValueNode>, 2>>) {
    if (is_constant_node((*inputs.index_mut(0)).opcode()) || *inputs.index_mut(0) > *inputs.index_mut(1))
        && !is_constant_node((*inputs.index_mut(1)).opcode())
    {
        swap_mut(inputs.index_mut(0), inputs.index_mut(1));
    }
}

pub trait FastHashCombineWithInputs<T, const INPUT_COUNT: usize>: Sized {
    unsafe fn fast_hash_combine(seed: usize, inputs: Ptr<T>) -> usize;
}

/// Hashes an already-constructed node the same way
/// MaglevReducer::add_new_node_or_get_equivalent hashes the same node at emission
/// time. `inputs` must already be canonicalized (see CanonicalizeCommutative).
pub unsafe fn hash_node<NodeT: Copy, T: Copy, const N: usize, const M: u16>(node: Ptr<NodeT>, inputs: Ptr<T>) -> u32
where
    usize: FastHashCombineWithInputs<T, N>,
{
    <usize as FastHashCombineWithInputs<T, N>>::fast_hash_combine(
        apply_4::<_, Ptr<HashNodeClosure<NodeT>>, _, M>(
            Ptr::to(&mut HashNodeClosure::<NodeT> { _empty: 0, _of: PhantomData }),
            node.cast::<NodeBase>().options(),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_assert_int32(node: Ptr<AssertInt32>, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<_, _, usize, _, _, AssertCondition, _, { NodeBase::OPCODE_OF_ASSERT_INT32 as u16 }, _>(
            Ptr::to(&mut HashNodeClosure::<AssertInt32> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_assert_peeled(node: Ptr<AssertPeeled>, inputs: Ptr<array_0_2<Ptr<ValueNode>>>) -> u32 {
    fast_hash_combine_with_inputs_0(
        apply::<_, TupleBool, _, usize, _, _, { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 }>(
            Ptr::to(&mut HashNodeClosure::<AssertPeeled> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_bigint_binary_operation(
    node: Ptr<BigIntBinaryOperation>,
    inputs: Ptr<array<Ptr<ValueNode>, 2>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleOperation, _, usize, _, _, { NodeBase::OPCODE_OF_BIGINT_BINARY_OPERATION as u16 }>(
            Ptr::to(&mut HashNodeClosure::<BigIntBinaryOperation> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_bigint_compare(node: Ptr<BigIntCompare>, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleOperation, _, usize, _, _, { NodeBase::OPCODE_OF_BIGINT_COMPARE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<BigIntCompare> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_detectable_callable(
    node: Ptr<CheckDetectableCallable>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_DETECTABLE_CALLABLE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckDetectableCallable> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_dynamic_value(
    node: Ptr<CheckDynamicValue>,
    inputs: Ptr<array<Ptr<ValueNode>, 2>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleDeoptimizeReason, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_DYNAMIC_VALUE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckDynamicValue> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_float64_same_value(
    node: Ptr<CheckFloat64SameValue>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<_, _, usize, _, _, Float64, _, { NodeBase::OPCODE_OF_CHECK_FLOAT64_SAME_VALUE as u16 }, _>(
            Ptr::to(&mut HashNodeClosure::<CheckFloat64SameValue> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_instance_type(
    node: Ptr<CheckInstanceType>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move_check_type(
            Ptr::to(&mut HashNodeClosure::<CheckInstanceType> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_int32_condition(
    node: Ptr<CheckInt32Condition>,
    inputs: Ptr<array<Ptr<ValueNode>, 2>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<_, _, usize, _, _, AssertCondition, _, { NodeBase::OPCODE_OF_CHECK_INT32_CONDITION as u16 }, _>(
            Ptr::to(&mut HashNodeClosure::<CheckInt32Condition> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_js_data_view_bounds(
    node: Ptr<CheckJSDataViewBounds>,
    inputs: Ptr<array<Ptr<ValueNode>, 2>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_JS_DATA_VIEW_BOUNDS as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckJSDataViewBounds> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_js_receiver_or_null_or_undefined(
    node: Ptr<CheckJSReceiverOrNullOrUndefined>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_JS_RECEIVER_OR_NULL_OR_UNDEFINED as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckJSReceiverOrNullOrUndefined> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_number(node: Ptr<CheckNumber>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleObjectConversion, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_NUMBER as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckNumber> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_string(node: Ptr<CheckString>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_STRING as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckString> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_string_or_oddball(
    node: Ptr<CheckStringOrOddball>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_STRING_OR_ODDBALL as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckStringOrOddball> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_string_or_string_wrapper(
    node: Ptr<CheckStringOrStringWrapper>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_STRING_OR_STRING_WRAPPER as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckStringOrStringWrapper> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_symbol(node: Ptr<CheckSymbol>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECK_SYMBOL as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckSymbol> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_value(node: Ptr<CheckValue>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<_, _, usize, _, _, HeapObjectRef, _, { NodeBase::OPCODE_OF_CHECK_VALUE as u16 }, _>(
            Ptr::to(&mut HashNodeClosure::<CheckValue> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_value_equals_int32(
    node: Ptr<CheckValueEqualsInt32>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<_, _, usize, _, _, i32, _, { NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_INT32 as u16 }, _>(
            Ptr::to(&mut HashNodeClosure::<CheckValueEqualsInt32> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_value_equals_string(
    node: Ptr<CheckValueEqualsString>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move::<
            _,
            _,
            usize,
            _,
            _,
            InternalizedStringRef,
            _,
            { NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_STRING as u16 },
            _,
        >(
            Ptr::to(&mut HashNodeClosure::<CheckValueEqualsString> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_checked_internalized_string(
    node: Ptr<CheckedInternalizedString>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECKED_INTERNALIZED_STRING as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckedInternalizedString> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_checked_number_or_oddball_to_float64(
    node: Ptr<CheckedNumberOrOddballToFloat64>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckedNumberOrOddballToFloat64> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_checked_number_or_oddball_to_holey_float64(
    node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckedNumberOrOddballToHoleyFloat64> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_checked_object_to_index(
    node: Ptr<CheckedObjectToIndex>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_CHECKED_OBJECT_TO_INDEX as u16 }>(
            Ptr::to(&mut HashNodeClosure::<CheckedObjectToIndex> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_compare(node: Ptr<Float64Compare>, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleOperation, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_COMPARE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64Compare> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_ieee754_binary(
    node: Ptr<Float64Ieee754Binary>,
    inputs: Ptr<array<Ptr<ValueNode>, 2>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleIeee754Function, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_IEEE754_BINARY as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64Ieee754Binary> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_ieee754_unary(
    node: Ptr<Float64Ieee754Unary>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleIeee754Function_2, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_IEEE754_UNARY as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64Ieee754Unary> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_round(node: Ptr<Float64Round>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleFloat64RoundKind, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_ROUND as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64Round> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_to_boolean(node: Ptr<Float64ToBoolean>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleBool, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64ToBoolean> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_to_silenced_float64(
    node: Ptr<Float64ToSilencedFloat64>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_4::<
            _,
            Ptr<HashNodeClosure<Float64ToSilencedFloat64>>,
            _,
            { NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 },
        >(
            Ptr::to(&mut HashNodeClosure::<Float64ToSilencedFloat64> { _empty: 0, _of: PhantomData }), node.options()
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_to_tagged(node: Ptr<Float64ToTagged>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleNumberConversionMode, _, usize, _, _, { NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Float64ToTagged> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_holey_float64_to_tagged(
    node: Ptr<HoleyFloat64ToTagged>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleNumberConversionMode, _, usize, _, _, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 }>(
            Ptr::to(&mut HashNodeClosure::<HoleyFloat64ToTagged> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_int32_compare(node: Ptr<Int32Compare>, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleOperation, _, usize, _, _, { NodeBase::OPCODE_OF_INT32_COMPARE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Int32Compare> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_int32_to_boolean(node: Ptr<Int32ToBoolean>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleBool, _, usize, _, _, { NodeBase::OPCODE_OF_INT32_TO_BOOLEAN as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Int32ToBoolean> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_int32_to_number(node: Ptr<Int32ToNumber>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleNumberConversionMode, _, usize, _, _, { NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(
            Ptr::to(&mut HashNodeClosure::<Int32ToNumber> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_int_ptr_to_boolean(node: Ptr<IntPtrToBoolean>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleBool, _, usize, _, _, { NodeBase::OPCODE_OF_INT_PTR_TO_BOOLEAN as u16 }>(
            Ptr::to(&mut HashNodeClosure::<IntPtrToBoolean> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_string_equal(node: Ptr<StringEqual>, inputs: Ptr<array<Ptr<ValueNode>, 2>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleStringEqualInputMode, _, usize, _, _, { NodeBase::OPCODE_OF_STRING_EQUAL as u16 }>(
            Ptr::to(&mut HashNodeClosure::<StringEqual> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_test_type_of(node: Ptr<TestTypeOf>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleLiteralFlag, _, usize, _, _, { NodeBase::OPCODE_OF_TEST_TYPE_OF as u16 }>(
            Ptr::to(&mut HashNodeClosure::<TestTypeOf> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_test_undetectable(node: Ptr<TestUndetectable>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_TEST_UNDETECTABLE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<TestUndetectable> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_throw_reference_error_if_tdz_hole(
    node: Ptr<ThrowReferenceErrorIfTdzHole>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleNameRef, _, usize, _, _, { NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE as u16 }>(
            Ptr::to(&mut HashNodeClosure::<ThrowReferenceErrorIfTdzHole> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_to_boolean(node: Ptr<ToBoolean>, inputs: Ptr<array<Ptr<ValueNode>, 1>>) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_TO_BOOLEAN as u16 }>(
            Ptr::to(&mut HashNodeClosure::<ToBoolean> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_to_boolean_logical_not(
    node: Ptr<ToBooleanLogicalNot>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, TupleCheckType, _, usize, _, _, { NodeBase::OPCODE_OF_TO_BOOLEAN_LOGICAL_NOT as u16 }>(
            Ptr::to(&mut HashNodeClosure::<ToBooleanLogicalNot> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_truncate_checked_number_or_oddball_to_int32(
    node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<TruncateCheckedNumberOrOddballToInt32> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_truncate_unsafe_number_or_oddball_to_int32(
    node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<TruncateUnsafeNumberOrOddballToInt32> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_unsafe_number_or_oddball_to_float64(
    node: Ptr<UnsafeNumberOrOddballToFloat64>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<UnsafeNumberOrOddballToFloat64> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_unsafe_number_or_oddball_to_holey_float64(
    node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
    inputs: Ptr<array<Ptr<ValueNode>, 1>>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply::<_, tuple_1_4, _, usize, _, _, { NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(
            Ptr::to(&mut HashNodeClosure::<UnsafeNumberOrOddballToHoleyFloat64> { _empty: 0, _of: PhantomData }),
            Ptr::to(&mut node.options()),
        ),
        inputs,
    ) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNodeClosure<NodeT> {
    pub _empty: u8,
    pub _of: PhantomData<NodeT>,
}

impl<NodeT: Copy> HashNodeClosure<NodeT> {
    #[inline]
    pub unsafe fn call<const N: u16>(&self) -> usize {
        fast_hash_combine_usize(hash_value_value_opcode(Opcode::from_raw(N)))
    }

    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy, const N: u16>(
        &self,
        opts: Ptr<opts_auto0>,
        opts_2: Ptr<opts_auto1>,
    ) -> usize
    where
        usize: FastHashCombineFloat64<opts_auto0, opts_auto1, Ptr<opts_auto0>, Ptr<opts_auto1>>,
    {
        <usize as FastHashCombineFloat64<opts_auto0, opts_auto1, Ptr<opts_auto0>, Ptr<opts_auto1>>>::fast_hash_combine(
            hash_value_value_opcode(Opcode::from_raw(N)),
            opts,
            opts_2,
        )
    }

    #[inline]
    pub unsafe fn call_3<opts_auto0: Copy, const N: u16>(&self, opts: Ptr<opts_auto0>) -> usize
    where
        usize: FastHashCombine<opts_auto0, Ptr<opts_auto0>>,
    {
        <usize as FastHashCombine<opts_auto0, Ptr<opts_auto0>>>::fast_hash_combine(
            hash_value_value_opcode(Opcode::from_raw(N)),
            opts,
        )
    }
}

impl HashNodeClosure<CheckInstanceType> {
    #[inline]
    pub unsafe fn call_instance_type(
        &self,
        opts: Ptr<CheckType>,
        opts_2: Ptr<InstanceType>,
        opts_3: Ptr<InstanceType>,
    ) -> usize {
        fast_hash_combine_with_3_args(
            hash_value_value_opcode(NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE),
            opts,
            opts_2,
            opts_3,
        )
    }
}

pub trait FastHashCombine<T, Args0>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: Ptr<T>) -> usize;
}

pub trait FastHashCombineFloat64<T, U, Args0, Args1>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: Ptr<T>, args_2: Ptr<U>) -> usize;
}
