// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-cse.h

use std::marker::PhantomData;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::tuple::{
    Get, Get_2, apply_hash_node_closure, apply_move_check_type, apply_move_move, apply_move_move_2, apply_tuple_3,
};
use crate::lib::type_traits::{Call, CallWith2Opts, CallWith3Opts, CallWithOpts};
use crate::lib::utility::swap_mut;
use crate::src::base::hashing::{
    HashValueWithCStr, HashValueWithId, HashValue_2, hash_value_i32, hash_value_usize, hash_value_value,
    hash_value_value_2, hash_value_value_3, hash_value_value_4,
};
use crate::src::common::globals::TypedArrayAccessMode;
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectRef, OptionalMapRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::base::hashing::hash_value_value_opcode;
use crate::src::copies::lib::tuple::{
    TupleFloat64, TupleHeapObjectRef, TupleInternalizedStringRef, apply_hash_node_closure_i32,
    apply_hash_node_closure_name_ref,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_reducer;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckFloat64SameValue, CheckInstanceType,
    CheckType, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString, Float64Ieee754BinaryIeee754Function,
    Float64Ieee754UnaryIeee754Function, Float64RoundKind, Float64ToSilencedFloat64, IsArrayLength, LoadType, NodeBase,
    NumberConversionMode, Opcode, PropertyKey, StringEqualInputMode, ThrowReferenceErrorIfTdzHole, ValueNode,
    is_constant_node,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::HashNode;
use crate::src::maglev::maglev_reducer::FastHashCombineI32;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;

#[inline]
pub unsafe fn fast_hash_combine_with_usize(seed: usize, h: usize) -> usize {
    // Implementation from boost. Good enough for GVN.
    h.wrapping_add(0x9e3779b9).wrapping_add(seed << 6).wrapping_add(seed >> 2)
}

pub unsafe fn gvn_hash_value<T: Copy>(in_: T) -> usize
where
    T: HashValueWithCStr<T>,
{
    <T as HashValueWithCStr<T>>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_5<T: Copy>(in_: T) -> usize
where
    T: HashValueWithId,
{
    <T as HashValueWithId>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_i32(in_: i32) -> usize { hash_value_i32(in_) }

pub unsafe fn gvn_hash_value_2<T: Copy>(in_: T) -> usize
where
    T: HashValueWithId,
{
    hash_value_value_2(in_)
}

pub unsafe fn gvn_hash_value_4<T: Copy>(in_: T) -> usize
where
    T: HashValue_2,
{
    hash_value_value_4(in_)
}

pub unsafe fn gvn_hash_value_3<T: Copy>(in_: *const T) -> usize { hash_value_value_3(in_) }

#[inline]
pub unsafe fn gvn_hash_value_map_ref(map: *const MapRef) -> usize { ObjectRef::hash_value(&raw const (*map).base.base) }

#[inline]
pub unsafe fn gvn_hash_value_register(reg: Register) -> usize { hash_value_i32(reg.index()) }

#[inline]
pub unsafe fn gvn_hash_value_property_key(key: PropertyKey) -> usize { hash_value_usize(key.data()) }

pub unsafe fn gvn_hash_value_map_ref_zone_compact_set(vector: *const ZoneCompactSet<MapRef>) -> usize {
    let mut hash = hash_value_usize((*vector).size());
    let mut begin = ZoneCompactSet::<MapRef>::begin(vector);
    let end = ZoneCompactSet::<MapRef>::end(vector);
    while begin.ne(end) {
        let e = begin.deref();
        hash = fast_hash_combine_with_usize(hash, gvn_hash_value_map_ref(&raw const e));
        ZoneCompactSetConstIterator::inc(&raw mut begin);
    }
    hash
}

pub unsafe fn fast_hash_combine_2(seed: usize) -> usize {
    let hash = seed;
    hash
}

pub unsafe fn fast_hash_combine<T: Copy>(seed: usize, args: *mut T) -> usize
where
    T: HashValueWithCStr<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args));
    hash
}

pub unsafe fn fast_hash_combine_bool_move(seed: usize, args: *mut bool) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_5(*args));
    hash
}

pub unsafe fn fast_hash_combine_3<T: Copy>(seed: usize, args: *const T) -> usize
where
    T: HashValueWithCStr<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args));
    hash
}

pub unsafe fn fast_hash_combine_bool(seed: usize, args: *const bool) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_5(*args));
    hash
}

pub unsafe fn fast_hash_combine_usize_i32(seed: usize, args: *const i32, args_2: *const DeoptimizeReason) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_6(seed: usize, args: *const u32) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args));
    hash
}

pub unsafe fn fast_hash_combine_usize_float64(
    seed: usize,
    args: *const Float64,
    args_2: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_4(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_map_ref(seed: usize, args: *const ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_map_ref_zone_compact_set(args));
    hash
}

pub unsafe fn fast_hash_combine_usize_deoptimize_reason<T: Copy>(
    seed: usize,
    args: *const T,
    args_2: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_name_ref(seed: usize, args: *const NameRef) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args));
    hash
}

pub unsafe fn fast_hash_combine_usize_assert_condition<T: Copy>(
    seed: usize,
    args: *const AssertCondition,
    args_2: *const T,
) -> usize
where
    T: HashValueWithCStr<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<AssertCondition>(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_instance_type(
    seed: usize,
    args: *const CheckType,
    args_2: *const InstanceType,
    args_3: *const InstanceType,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_3));
    hash
}

pub unsafe fn fast_hash_combine_usize_i32_ref<T: Copy>(seed: usize, args: *mut i32, args_2: *mut T) -> usize
where
    T: HashValueWithCStr<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_property_constness(
    seed: usize,
    args: *mut i32,
    args_2: *mut NodeType,
    args_3: *mut PropertyConstness,
    args_4: *mut PropertyKey,
    args_5: *mut IsArrayLength,
    args_6: *mut OptionalMapRef,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_property_key(*args_4));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_5));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_4(*args_6));
    hash
}

pub unsafe fn fast_hash_combine_5(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args));
    hash
}

pub unsafe fn fast_hash_combine_property_constness_ref(
    seed: usize,
    args: *mut u32,
    args_2: *mut NodeType,
    args_3: *mut PropertyConstness,
    args_4: *mut PropertyKey,
    args_5: *mut IsArrayLength,
    args_6: *mut OptionalMapRef,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_5(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_property_key(*args_4));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_5));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_4(*args_6));
    hash
}

pub unsafe fn fast_hash_combine_4(seed: usize, args: *mut u32) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args));
    hash
}

pub unsafe fn fast_hash_combine_usize_float64_ref(
    seed: usize,
    args: *mut Float64,
    args_2: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_4(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_map_ref_move(seed: usize, args: *mut ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_map_ref_zone_compact_set(args));
    hash
}

pub unsafe fn fast_hash_combine_usize<T: Copy, U: Copy>(seed: usize, args: *mut T, args_2: *mut U) -> usize
where
    U: HashValueWithCStr<U>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_name_ref_ref(seed: usize, args: *mut NameRef) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args));
    hash
}

pub unsafe fn fast_hash_combine_i32(
    seed: usize,
    args: *mut NameRef,
    args_2: *mut WeakHomomorphicFixedArrayRef,
    args_3: *mut i32,
    args_4: *mut CheckType,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_3(args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_i32(*args_3));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_4));
    hash
}

pub unsafe fn fast_hash_combine_usize_3(seed: usize, args: *mut Register, args_2: *mut NodeType) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_register(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_usize_2<T: Copy>(seed: usize, args: *mut AssertCondition, args_2: *mut T) -> usize
where
    T: HashValueWithCStr<T>,
{
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value::<AssertCondition>(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args_2));
    hash
}

pub unsafe fn fast_hash_combine_instance_type_ref(
    seed: usize,
    args: *mut CheckType,
    args_2: *mut InstanceType,
    args_3: *mut InstanceType,
) -> usize {
    let mut hash = seed;
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value(*args));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_2));
    hash = fast_hash_combine_with_usize(hash, gvn_hash_value_2(*args_3));
    hash
}

impl<T: Copy> FastHashCombine<*mut Operation, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Operation) -> Self { fast_hash_combine::<Operation>(seed, args) }
}

rt::forward!(usize as FastHashCombine<*mut DeoptimizeReason, DeoptimizeReason>: fast_hash_combine(seed: Self, args: *mut DeoptimizeReason) -> Self = fast_hash_combine::<DeoptimizeReason>);
rt::forward!(usize as FastHashCombine<*mut ElementsKind, *mut ElementsKind>: fast_hash_combine(seed: Self, args: *mut ElementsKind) -> Self = fast_hash_combine::<ElementsKind>);

impl<T: Copy> FastHashCombine<*mut ObjectConversion, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut ObjectConversion) -> Self {
        fast_hash_combine::<ObjectConversion>(seed, args)
    }
}

rt::forward!(usize as FastHashCombine<*mut TypedArrayAccessMode, TypedArrayAccessMode>: fast_hash_combine(seed: Self, args: *mut TypedArrayAccessMode) -> Self = fast_hash_combine::<TypedArrayAccessMode>);
rt::forward!(usize as FastHashCombine<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode, BuiltinStringPrototypeCharCodeOrCodePointAtMode>: fast_hash_combine(seed: Self, args: *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode) -> Self = fast_hash_combine::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>);

impl<T: Copy> FastHashCombine<*mut CheckType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut CheckType) -> Self { fast_hash_combine::<CheckType>(seed, args) }
}

rt::forward!(usize as FastHashCombine<*mut Float64Ieee754BinaryIeee754Function, Float64Ieee754BinaryIeee754Function>: fast_hash_combine(seed: Self, args: *mut Float64Ieee754BinaryIeee754Function) -> Self = fast_hash_combine::<Float64Ieee754BinaryIeee754Function>);
rt::forward!(usize as FastHashCombine<*mut Float64Ieee754UnaryIeee754Function, Float64Ieee754UnaryIeee754Function>: fast_hash_combine(seed: Self, args: *mut Float64Ieee754UnaryIeee754Function) -> Self = fast_hash_combine::<Float64Ieee754UnaryIeee754Function>);

impl<T: Copy> FastHashCombine<*mut Float64RoundKind, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Float64RoundKind) -> Self {
        fast_hash_combine::<Float64RoundKind>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<*mut LoadType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut LoadType) -> Self { fast_hash_combine::<LoadType>(seed, args) }
}

rt::forward!(usize as FastHashCombine<*mut NumberConversionMode, NumberConversionMode>: fast_hash_combine(seed: Self, args: *mut NumberConversionMode) -> Self = fast_hash_combine::<NumberConversionMode>);
rt::forward!(usize as FastHashCombine<*mut StringEqualInputMode, StringEqualInputMode>: fast_hash_combine(seed: Self, args: *mut StringEqualInputMode) -> Self = fast_hash_combine::<StringEqualInputMode>);
rt::forward!(usize as FastHashCombine<*mut bool, bool>: fast_hash_combine(seed: Self, args: *mut bool) -> Self = fast_hash_combine_bool_move);
rt::forward!(usize as FastHashCombine<*const Operation, *const Operation>: fast_hash_combine(seed: Self, args: *const Operation) -> Self = fast_hash_combine_3::<Operation>);
rt::forward!(usize as FastHashCombine<*const DeoptimizeReason, *const DeoptimizeReason>: fast_hash_combine(seed: Self, args: *const DeoptimizeReason) -> Self = fast_hash_combine_3::<DeoptimizeReason>);
rt::forward!(usize as FastHashCombine<*const ObjectConversion, *const ObjectConversion>: fast_hash_combine(seed: Self, args: *const ObjectConversion) -> Self = fast_hash_combine_3::<ObjectConversion>);
rt::forward!(usize as FastHashCombine<*const LiteralFlag, *const LiteralFlag>: fast_hash_combine(seed: Self, args: *const LiteralFlag) -> Self = fast_hash_combine_3::<LiteralFlag>);
rt::forward!(usize as FastHashCombine<*const CheckType, *const CheckType>: fast_hash_combine(seed: Self, args: *const CheckType) -> Self = fast_hash_combine_3::<CheckType>);
rt::forward!(usize as FastHashCombine<*const Float64Ieee754BinaryIeee754Function, *const Float64Ieee754BinaryIeee754Function>: fast_hash_combine(seed: Self, args: *const Float64Ieee754BinaryIeee754Function) -> Self = fast_hash_combine_3::<Float64Ieee754BinaryIeee754Function>);
rt::forward!(usize as FastHashCombine<*const Float64Ieee754UnaryIeee754Function, *const Float64Ieee754UnaryIeee754Function>: fast_hash_combine(seed: Self, args: *const Float64Ieee754UnaryIeee754Function) -> Self = fast_hash_combine_3::<Float64Ieee754UnaryIeee754Function>);
rt::forward!(usize as FastHashCombine<*const Float64RoundKind, *const Float64RoundKind>: fast_hash_combine(seed: Self, args: *const Float64RoundKind) -> Self = fast_hash_combine_3::<Float64RoundKind>);
rt::forward!(usize as FastHashCombine<*const NumberConversionMode, *const NumberConversionMode>: fast_hash_combine(seed: Self, args: *const NumberConversionMode) -> Self = fast_hash_combine_3::<NumberConversionMode>);
rt::forward!(usize as FastHashCombine<*const StringEqualInputMode, *const StringEqualInputMode>: fast_hash_combine(seed: Self, args: *const StringEqualInputMode) -> Self = fast_hash_combine_3::<StringEqualInputMode>);
rt::forward!(usize as FastHashCombine<*const bool, *const bool>: fast_hash_combine(seed: Self, args: *const bool) -> Self = fast_hash_combine_bool);

impl FastHashCombine<*const u32, *const u32> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const u32) -> Self { fast_hash_combine_6(seed, args) }
}

rt::forward!(usize as FastHashCombineAssertCondition<Float64, DeoptimizeReason, *const Float64, *const DeoptimizeReason>: fast_hash_combine(seed: Self, args: *const Float64, args_2: *const DeoptimizeReason) -> Self = fast_hash_combine_usize_float64);

impl<T: Copy> FastHashCombineAssertCondition<AssertCondition, T, *const AssertCondition, *const T> for usize
where
    T: HashValueWithCStr<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const AssertCondition, args_2: *const T) -> Self {
        fast_hash_combine_usize_assert_condition::<T>(seed, args, args_2)
    }
}

impl<T: Copy, U: Copy> maglev_reducer::FastHashCombine<i32, T, *mut i32, U> for usize
where
    T: HashValueWithCStr<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut i32, args_2: *mut T) -> Self {
        fast_hash_combine_usize_i32_ref::<T>(seed, args, args_2)
    }
}

impl<T: Copy> FastHashCombineI32<i32, T, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>
    for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        seed: Self,
        args: *mut i32,
        args_2: *mut NodeType,
        args_3: *mut PropertyConstness,
        args_4: *mut PropertyKey,
        args_5: *mut IsArrayLength,
        args_6: *mut OptionalMapRef,
    ) -> Self {
        fast_hash_combine_property_constness(seed, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<T: Copy> FastHashCombine<*mut i32, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut i32) -> Self { fast_hash_combine_5(seed, args) }
}

rt::forward!(usize as FastHashCombineI32<u32, *mut u32, *mut NodeType, *mut PropertyConstness, *mut PropertyKey, *mut IsArrayLength, *mut OptionalMapRef>: fast_hash_combine(seed: Self, args: *mut u32, args_2: *mut NodeType, args_3: *mut PropertyConstness, args_4: *mut PropertyKey, args_5: *mut IsArrayLength, args_6: *mut OptionalMapRef) -> Self = fast_hash_combine_property_constness_ref);

impl<T: Copy> FastHashCombine<*mut u32, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut u32) -> Self { fast_hash_combine_4(seed, args) }
}

rt::forward!(usize as maglev_reducer::FastHashCombine<Float64, DeoptimizeReason, *mut Float64, *mut DeoptimizeReason>: fast_hash_combine(seed: Self, args: *mut Float64, args_2: *mut DeoptimizeReason) -> Self = fast_hash_combine_usize_float64_ref);

impl<T: Copy, U: Copy> maglev_reducer::FastHashCombine<HeapObjectRef, DeoptimizeReason, T, U> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut HeapObjectRef, args_2: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize::<HeapObjectRef, DeoptimizeReason>(seed, args, args_2)
    }
}

rt::forward!(usize as maglev_reducer::FastHashCombine<InternalizedStringRef, DeoptimizeReason, *mut InternalizedStringRef, *mut DeoptimizeReason>: fast_hash_combine(seed: Self, args: *mut InternalizedStringRef, args_2: *mut DeoptimizeReason) -> Self = fast_hash_combine_usize::<InternalizedStringRef, DeoptimizeReason>);
rt::forward!(usize as maglev_reducer::FastHashCombine<JSTypedArrayRef, ElementsKind, *mut JSTypedArrayRef, *mut ElementsKind>: fast_hash_combine(seed: Self, args: *mut JSTypedArrayRef, args_2: *mut ElementsKind) -> Self = fast_hash_combine_usize::<JSTypedArrayRef, ElementsKind>);

pub unsafe fn fast_hash_combine_with_inputs<T: Copy>(seed: usize, inputs: *mut T) -> usize
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
{
    let mut hash = seed;
    for inp in rt::each(<T as Begin<*mut ValueNode>>::begin(inputs).__i, <T as End<*mut ValueNode>>::end(inputs).__i) {
        hash = fast_hash_combine_with_usize(hash, hash_value_value(*inp));
    }
    hash
}

pub trait Begin<_Tp>: Sized {
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp>;
}

pub trait End<_Tp>: Sized {
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp>;
}

/// Canonicalizes the input order of a commutative node so that `a op b` and
/// `b op a` hash and compare equal. A no-op for non-commutative nodes.
pub unsafe fn canonicalize_commutative(inputs: *mut array<*mut ValueNode, 2>) {
    if (is_constant_node(NodeBase::opcode(&raw const (**array::index_mut(inputs, 0)).base.base))
        || *array::index_mut(inputs, 0) > *array::index_mut(inputs, 1))
        && !is_constant_node(NodeBase::opcode(&raw const (**array::index_mut(inputs, 1)).base.base))
    {
        swap_mut(array::index_mut(inputs, 0), array::index_mut(inputs, 1));
    }
}

/// Hashes an already-constructed node the same way
/// MaglevReducer::AddNewNodeOrGetEquivalent hashes the same node at emission
/// time. `inputs` must already be canonicalized (see CanonicalizeCommutative).
pub unsafe fn hash_node<NodeT: Copy, T: Copy, const N: u16>(node: *const NodeT, inputs: *mut T) -> u32
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
{
    fast_hash_combine_with_inputs(
        apply_tuple_3::<HashNodeClosure<NodeT>, *mut HashNodeClosure<NodeT>, usize, N>(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: PhantomData },
            NodeBase::options(node as *const NodeBase),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_3<NodeT: Copy, const N: usize, T: Copy, U: Copy, V: Copy, const M: u16>(
    node: *const NodeT,
    inputs: *mut array<*mut ValueNode, N>,
) -> u32
where
    usize: FastHashCombineAssertCondition<U, V, *const U, *const V>,
    *mut T: Get<U, V> + Get_2<V, U>,
    NodeT: Options<T>,
{
    fast_hash_combine_with_inputs(
        apply_move_move_2::<_, _, _, U, V, M, _>(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: PhantomData },
            &mut <NodeT as Options<T>>::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_2<NodeT: Copy, T: Copy, U: Copy, V: Copy, const N: u16>(
    node: *const NodeT,
    inputs: *mut T,
) -> u32
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
    usize: FastHashCombine<*const V, *const V>,
    *mut U: gmock_internal_utils::Get<V>,
    NodeT: Options<U>,
{
    fast_hash_combine_with_inputs(
        apply_move_move::<_, _, _, V, N, _, _>(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: PhantomData },
            &mut <NodeT as Options<U>>::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_instance_type(
    node: *const CheckInstanceType,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_move_check_type(
            &mut HashNodeClosure::<CheckInstanceType> { _empty: 0, _of: PhantomData },
            &mut CheckInstanceType::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_4<NodeT: Copy, T: Copy, U: Copy, const N: u16>(
    node: *const NodeT,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32
where
    *mut T: Get<U, DeoptimizeReason> + Get_2<DeoptimizeReason, U>,
    NodeT: Options<T>,
{
    fast_hash_combine_with_inputs(
        apply_hash_node_closure::<_, _, U, N>(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: PhantomData },
            &mut <NodeT as Options<T>>::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_check_value_equals_int32(
    node: *const CheckValueEqualsInt32,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_hash_node_closure_i32(
            &mut HashNodeClosure::<CheckValueEqualsInt32> { _empty: 0, _of: PhantomData },
            &mut CheckValueEqualsInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_to_silenced_float64(
    node: *const Float64ToSilencedFloat64,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_tuple_3::<
            HashNodeClosure<Float64ToSilencedFloat64>,
            *mut HashNodeClosure<Float64ToSilencedFloat64>,
            usize,
            { NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 },
        >(
            &mut HashNodeClosure::<Float64ToSilencedFloat64> { _empty: 0, _of: PhantomData },
            Float64ToSilencedFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_throw_reference_error_if_tdz_hole(
    node: *const ThrowReferenceErrorIfTdzHole,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs(
        apply_hash_node_closure_name_ref(
            &mut HashNodeClosure::<ThrowReferenceErrorIfTdzHole> { _empty: 0, _of: PhantomData },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        ),
        inputs,
    ) as u32
}

pub trait Options<T>: Sized {
    unsafe fn options(this: *const Self) -> T;
}

impl<T: Copy, U: Copy, V: Copy, const N: u16> HashNode<2, U, V, N> for *const T
where
    V: HashValueWithCStr<V>,
    *mut U: Get<AssertCondition, V> + Get_2<V, AssertCondition>,
    T: Options<U>,
{
    #[inline(always)]
    unsafe fn hash_node(node: Self, inputs: *mut array<*mut ValueNode, 2>) -> u32 {
        hash_node_3::<T, 2, U, AssertCondition, V, N>(node, inputs)
    }
}

rt::forward!(*const CheckFloat64SameValue as HashNode<1, (), (), 0>: hash_node(node: Self, inputs: *mut array<*mut ValueNode, 1>) -> u32 = hash_node_3::<CheckFloat64SameValue, 1, TupleFloat64, Float64, DeoptimizeReason, { NodeBase::OPCODE_OF_CHECK_FLOAT64_SAME_VALUE as u16 }>);
rt::forward!(*const CheckValue as HashNode<1, (), (), 0>: hash_node(node: Self, inputs: *mut array<*mut ValueNode, 1>) -> u32 = hash_node_4::<CheckValue, TupleHeapObjectRef, HeapObjectRef, { NodeBase::OPCODE_OF_CHECK_VALUE as u16 }>);
rt::forward!(*const CheckValueEqualsString as HashNode<1, (), (), 0>: hash_node(node: Self, inputs: *mut array<*mut ValueNode, 1>) -> u32 = hash_node_4::<CheckValueEqualsString, TupleInternalizedStringRef, InternalizedStringRef, { NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_STRING as u16 }>);
rt::forward!(*const CheckValueEqualsInt32 as HashNode<1, (), (), 0>: hash_node(node: Self, inputs: *mut array<*mut ValueNode, 1>) -> u32 = hash_node_check_value_equals_int32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNodeClosure<NodeT> {
    pub _empty: u8,
    pub _of: PhantomData<NodeT>,
}

impl<NodeT: Copy> HashNodeClosure<NodeT> {
    #[inline]
    pub unsafe fn call<const N: u16>(this: *const Self) -> usize {
        fast_hash_combine_2(hash_value_value_opcode(Opcode::from_raw(N)))
    }

    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy, const N: u16>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const opts_auto1,
    ) -> usize
    where
        usize: FastHashCombineAssertCondition<opts_auto0, opts_auto1, *const opts_auto0, *const opts_auto1>,
    {
        <usize as FastHashCombineAssertCondition<opts_auto0, opts_auto1, *const opts_auto0, *const opts_auto1>>::fast_hash_combine(hash_value_value_opcode(Opcode::from_raw(N)), opts, opts_2)
    }

    #[inline]
    pub unsafe fn call_3<opts_auto0: Copy, const N: u16>(this: *const Self, opts: *const opts_auto0) -> usize
    where
        usize: FastHashCombine<*const opts_auto0, *const opts_auto0>,
    {
        <usize as FastHashCombine<*const opts_auto0, *const opts_auto0>>::fast_hash_combine(
            hash_value_value_opcode(Opcode::from_raw(N)),
            opts,
        )
    }

    #[inline]
    pub unsafe fn call_deoptimize_reason<opts_auto0: Copy, const N: u16>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_usize_deoptimize_reason(hash_value_value_opcode(Opcode::from_raw(N)), opts, opts_2)
    }
}

impl HashNodeClosure<CheckInstanceType> {
    #[inline]
    pub unsafe fn call_instance_type(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> usize {
        fast_hash_combine_instance_type(
            hash_value_value_opcode(NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE),
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl HashNodeClosure<CheckValueEqualsInt32> {
    #[inline]
    pub unsafe fn call_deoptimize_reason_i32(
        this: *const Self,
        opts: *const i32,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_usize_i32(hash_value_value_opcode(NodeBase::OPCODE_OF_CHECK_VALUE_EQUALS_INT32), opts, opts_2)
    }
}

impl HashNodeClosure<ThrowReferenceErrorIfTdzHole> {
    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(this: *const Self, opts: *const NameRef) -> usize {
        fast_hash_combine_name_ref(hash_value_value_opcode(NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE), opts)
    }
}

pub trait FastHashCombine<T, Args0>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: T) -> usize;
}

pub trait FastHashCombineAssertCondition<T, U, Args0, Args1>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: Args0, args_2: Args1) -> usize;
}

impl<NodeT: Copy, const N: u16> Call<usize, N> for HashNodeClosure<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> usize { HashNodeClosure::<NodeT>::call::<N>(this) }
}

impl<opts_auto0: Copy, opts_auto1: Copy, NodeT: Copy, const N: u16> CallWith2Opts<opts_auto0, opts_auto1, usize, N, ()>
    for HashNodeClosure<NodeT>
where
    usize: FastHashCombineAssertCondition<opts_auto0, opts_auto1, *const opts_auto0, *const opts_auto1>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0, opts_2: *const opts_auto1) -> usize {
        HashNodeClosure::<NodeT>::call_2::<opts_auto0, opts_auto1, N>(this, opts, opts_2)
    }
}

impl<opts_auto0: Copy, NodeT: Copy, const N: u16> CallWithOpts<opts_auto0, usize, N, (), ()> for HashNodeClosure<NodeT>
where
    usize: FastHashCombine<*const opts_auto0, *const opts_auto0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0) -> usize {
        HashNodeClosure::<NodeT>::call_3::<opts_auto0, N>(this, opts)
    }
}

rt::forward!(HashNodeClosure<CheckInstanceType> as CallWith3Opts<usize>: call(this: *const Self, opts: *const CheckType, opts_2: *const InstanceType, opts_3: *const InstanceType) -> usize = Self::call_instance_type);
