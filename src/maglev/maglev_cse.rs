// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-cse.h

use crate::experimental::redline::commands::selftest_selection;
use crate::lib::array::{Begin, End, array};
use crate::lib::tuple::{Apply_3, apply_tuple_3};
use crate::lib::utility::swap_ref;
use crate::src::base::hashing::{
    HashValue, HashValue_2, hash_value_i32, hash_value_usize, hash_value_v, hash_value_v_2, hash_value_v_3,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{MaybeAssignedFlag, TypedArrayAccessMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectRef, OptionalRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::base::hashing::hash_value_v_opcode;
use crate::src::copies::lib::tuple::apply_hash_node_closure;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckInstanceType, CheckType,
    Float64Ieee754BinaryIeee754Function, Float64Ieee754UnaryIeee754Function, Float64RoundKind,
    Float64ToSilencedFloat64, IsArrayLength, LoadType, NodeBase, NumberConversionMode, Opcode, Options, PropertyKey,
    StringEqualInputMode, ThrowReferenceErrorIfTdzHole, ValueNode, is_constant_node,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};

#[inline]
pub unsafe fn fast_hash_combine_with_h(seed: usize, h: usize) -> usize {
    // Implementation from boost. Good enough for GVN.
    h.wrapping_add(0x9e3779b9).wrapping_add(seed << 6).wrapping_add(seed >> 2)
}

pub unsafe fn gvn_hash_value<T: Copy>(in_: T) -> usize
where
    T: HashValue_2<T>,
{
    <T as HashValue_2<T>>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_2<T: Copy>(in_: T) -> usize
where
    T: HashValue,
{
    <T as HashValue>::hash_value(in_)
}

pub unsafe fn gvn_hash_value_i32(in_: i32) -> usize { hash_value_i32(in_) }

pub unsafe fn gvn_hash_value_3<T: Copy>(in_: T) -> usize
where
    T: HashValue,
{
    hash_value_v_2::<T>(in_)
}

pub unsafe fn gvn_hash_value_4<T: Copy>(in_: *const T) -> usize { hash_value_v_3::<T>(in_) }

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
        hash = fast_hash_combine_with_h(hash, gvn_hash_value_map_ref(&raw const e));
        ZoneCompactSetConstIterator::inc(&raw mut begin);
    }
    hash
}

pub unsafe fn fast_hash_combine_2(seed: usize) -> usize {
    let hash = seed;
    hash
}

pub unsafe fn fast_hash_combine<T: Copy, Args0: Copy>(seed: usize, args: T) -> usize
where
    FastHashCombineClosure_3<Args0, T>: Call_6,
{
    let mut hash = seed;
    <FastHashCombineClosure_3<Args0, T> as Call_6>::call(&FastHashCombineClosure_3::<Args0, T> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub trait FastHashCombine<T, Args0>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: T) -> usize;
}

pub unsafe fn fast_hash_combine_bool_move(seed: usize, args: *mut bool) -> usize {
    let mut hash = seed;
    FastHashCombineClosure_3::<bool, *mut bool>::call_bool(&FastHashCombineClosure_3::<bool, *mut bool> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_bool(seed: usize, args: *const bool) -> usize {
    let mut hash = seed;
    <FastHashCombineClosure_3<*const bool>>::call_bool(&FastHashCombineClosure_3::<*const bool, *const bool> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub trait FastHashCombine_2<T, U, Args0, Args1>: Sized {
    unsafe fn fast_hash_combine(seed: usize, args: T, args_3: U) -> usize;
}

pub unsafe fn fast_hash_combine_usize_i32(seed: usize, args: *const i32, args_3: *const DeoptimizeReason) -> usize {
    let mut hash = seed;
    let t = FastHashCombineClosure::<*const i32, *const DeoptimizeReason, *const i32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    <FastHashCombineClosure<*const i32, *const DeoptimizeReason>>::call_i32(&raw const t);
    FastHashCombineClosureI32DeoptimizeReason::call_2(&FastHashCombineClosureI32DeoptimizeReason {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_4(seed: usize, args: *const u32) -> usize {
    let mut hash = seed;
    <FastHashCombineClosure_3<*const u32>>::call_3(&FastHashCombineClosure_3::<*const u32, *const u32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize<T: Copy, U: Copy, Args0: Copy, Args1: Copy>(
    seed: usize,
    args: T,
    args_3: U,
) -> usize
where
    FastHashCombineClosure<Args0, Args1, T>: Call_5,
    FastHashCombineClosure<Args0, Args1, U>: Call_5,
{
    let mut hash = seed;
    let t = FastHashCombineClosure::<Args0, Args1, T> { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    <FastHashCombineClosure<Args0, Args1, T> as Call_5>::call(&raw const t);
    <FastHashCombineClosure<Args0, Args1, U> as Call_5>::call(&FastHashCombineClosure::<Args0, Args1, U> {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_map_ref_zone_compact_set(seed: usize, args: *const ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    <FastHashCombineClosure_3<*const ZoneCompactSet<MapRef>>>::call_map_ref(&FastHashCombineClosure_3::<
        *const ZoneCompactSet<MapRef>,
        *const ZoneCompactSet<MapRef>,
    > {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize_deoptimize_reason<T: Copy>(
    seed: usize,
    args: *const T,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t = FastHashCombineClosure::<*const T, *const DeoptimizeReason, *const T> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    <FastHashCombineClosure<*const T, *const DeoptimizeReason>>::call_3(&raw const t);
    FastHashCombineClosure::<*const T, *const DeoptimizeReason, *const DeoptimizeReason>::call_2(
        &FastHashCombineClosure::<*const T, *const DeoptimizeReason, *const DeoptimizeReason> {
            hash: &raw mut hash,
            args: args_3,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_name_ref(seed: usize, args: *const NameRef) -> usize {
    let mut hash = seed;
    <FastHashCombineClosure_3<*const NameRef>>::call_name_ref(&FastHashCombineClosure_3::<
        *const NameRef,
        *const NameRef,
    > {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_check_type<T: Copy, Args1: Copy, Args0: Copy>(
    seed: usize,
    args: T,
    args_3: Args1,
    args_4: Args1,
) -> usize
where
    FastHashCombineClosureCheckType<Args0, Args1, T>: Call_7,
    FastHashCombineClosureCheckType<Args0, Args1>: Call_4 + Call_4,
{
    let mut hash = seed;
    let t =
        FastHashCombineClosureCheckType::<Args0, Args1, T> { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    <FastHashCombineClosureCheckType<Args0, Args1, T> as Call_7>::call(&raw const t);
    let t_2 = FastHashCombineClosureCheckType::<Args0, Args1, Args1> {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    <FastHashCombineClosureCheckType<Args0, Args1> as Call_4>::call(&raw const t_2);
    <FastHashCombineClosureCheckType<Args0, Args1> as Call_4>::call(&FastHashCombineClosureCheckType::<
        Args0,
        Args1,
        Args1,
    > {
        hash: &raw mut hash,
        args: args_4,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize_i32_ref<T: Copy, Args1: Copy>(
    seed: usize,
    args: *mut i32,
    args_3: *mut T,
) -> usize
where
    T: HashValue_2<T>,
{
    let mut hash = seed;
    let t = FastHashCombineClosure::<*mut i32, Args1, *mut i32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    <FastHashCombineClosure<*mut i32, Args1>>::call_4(&raw const t);
    FastHashCombineClosure::<*mut i32, Args1, *mut T>::call(&FastHashCombineClosure::<*mut i32, Args1, *mut T> {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_3<
    T: Copy,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
>(
    seed: usize,
    args: *mut T,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalRef<MapRef>,
) -> usize
where
    FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, T>: Call,
{
    let mut hash = seed;
    let t = FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, T> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    <FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, T> as Call>::call(&raw const t);
    let t_2 = FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, NodeType> {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    };
    FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, NodeType>::call_3(&raw const t_2);
    let t_3 = FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, PropertyConstness> {
        hash: &raw mut hash,
        args: args_4,
        _of: std::marker::PhantomData,
    };
    FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, PropertyConstness>::call(&raw const t_3);
    let t_4 = FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, PropertyKey> {
        hash: &raw mut hash,
        args: args_5,
        _of: std::marker::PhantomData,
    };
    FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, PropertyKey>::call_2(&raw const t_4);
    let t_5 = FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, IsArrayLength> {
        hash: &raw mut hash,
        args: args_6,
        _of: std::marker::PhantomData,
    };
    FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, IsArrayLength>::call(&raw const t_5);
    FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, OptionalRef<MapRef>>::call(
        &FastHashCombineClosure_2::<Args0, Args1, Args2, Args3, Args4, Args5, OptionalRef<MapRef>> {
            hash: &raw mut hash,
            args: args_7,
            _of: std::marker::PhantomData,
        },
    );
    hash
}

pub unsafe fn fast_hash_combine_5<Args0: Copy>(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    FastHashCombineClosure_3::<Args0, *mut i32>::call_4(&FastHashCombineClosure_3::<Args0, *mut i32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_6<Args0: Copy>(seed: usize, args: *mut u32) -> usize {
    let mut hash = seed;
    FastHashCombineClosure_3::<Args0, *mut u32>::call_5(&FastHashCombineClosure_3::<Args0, *mut u32> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_map_ref_zone_compact_set_move(seed: usize, args: *mut ZoneCompactSet<MapRef>) -> usize {
    let mut hash = seed;
    FastHashCombineClosureMapRef::call_map_ref(&FastHashCombineClosureMapRef {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize_2<T: Copy, U: Copy, Args0: Copy, Args1: Copy>(
    seed: usize,
    args: *mut T,
    args_3: *mut U,
) -> usize
where
    U: HashValue_2<U>,
{
    let mut hash = seed;
    let t = FastHashCombineClosure::<Args0, Args1, *mut T> { hash: &raw mut hash, args, _of: std::marker::PhantomData };
    FastHashCombineClosure::<Args0, Args1, *mut T>::call_5(&raw const t);
    FastHashCombineClosure::<Args0, Args1, *mut U>::call(&FastHashCombineClosure::<Args0, Args1, *mut U> {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_name_ref_ref(seed: usize, args: *mut NameRef) -> usize {
    let mut hash = seed;
    <FastHashCombineClosure_3<*mut NameRef>>::call_name_ref_ref(&FastHashCombineClosure_3::<
        *mut NameRef,
        *mut NameRef,
    > {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    });
    hash
}

pub unsafe fn fast_hash_combine_i32(
    seed: usize,
    args: *mut NameRef,
    args_3: *mut WeakHomomorphicFixedArrayRef,
    args_4: *mut i32,
    args_5: *mut CheckType,
) -> usize {
    let mut hash = seed;
    let t = FastHashCombineClosureNameRef::<NameRef> { hash: &raw mut hash, args };
    FastHashCombineClosureNameRef::<NameRef>::call(&raw const t);
    let t_2 = FastHashCombineClosureNameRef::<WeakHomomorphicFixedArrayRef> { hash: &raw mut hash, args: args_3 };
    FastHashCombineClosureNameRef::<WeakHomomorphicFixedArrayRef>::call(&raw const t_2);
    let t_3 = FastHashCombineClosureNameRef::<i32> { hash: &raw mut hash, args: args_4 };
    FastHashCombineClosureNameRef::<i32>::call_name_ref(&raw const t_3);
    FastHashCombineClosureNameRef::<CheckType>::call_name_ref(&FastHashCombineClosureNameRef::<CheckType> {
        hash: &raw mut hash,
        args: args_5,
    });
    hash
}

pub unsafe fn fast_hash_combine_usize_3<Args0: Copy, Args1: Copy>(
    seed: usize,
    args: *mut Register,
    args_3: *mut NodeType,
) -> usize {
    let mut hash = seed;
    let t = FastHashCombineClosure::<Args0, Args1, *mut Register> {
        hash: &raw mut hash,
        args,
        _of: std::marker::PhantomData,
    };
    FastHashCombineClosure::<Args0, Args1, *mut Register>::call_7(&raw const t);
    FastHashCombineClosure::<Args0, Args1, *mut NodeType>::call_6(&FastHashCombineClosure::<
        Args0,
        Args1,
        *mut NodeType,
    > {
        hash: &raw mut hash,
        args: args_3,
        _of: std::marker::PhantomData,
    });
    hash
}

impl<T: Copy> FastHashCombine<*mut Operation, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Operation) -> Self {
        fast_hash_combine::<*mut Operation, T>(seed, args)
    }
}

impl FastHashCombine<*const Operation, *const Operation> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const Operation) -> Self {
        fast_hash_combine::<*const Operation, *const Operation>(seed, args)
    }
}

impl FastHashCombine<*const DeoptimizeReason, *const DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const DeoptimizeReason) -> Self {
        fast_hash_combine::<*const DeoptimizeReason, *const DeoptimizeReason>(seed, args)
    }
}

impl FastHashCombine<*const ObjectConversion, *const ObjectConversion> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const ObjectConversion) -> Self {
        fast_hash_combine::<*const ObjectConversion, *const ObjectConversion>(seed, args)
    }
}

impl FastHashCombine<*const LiteralFlag, *const LiteralFlag> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const LiteralFlag) -> Self {
        fast_hash_combine::<*const LiteralFlag, *const LiteralFlag>(seed, args)
    }
}

impl FastHashCombine<*const CheckType, *const CheckType> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const CheckType) -> Self {
        fast_hash_combine::<*const CheckType, *const CheckType>(seed, args)
    }
}

impl FastHashCombine<*const Float64Ieee754BinaryIeee754Function, *const Float64Ieee754BinaryIeee754Function> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const Float64Ieee754BinaryIeee754Function) -> Self {
        fast_hash_combine::<*const Float64Ieee754BinaryIeee754Function, *const Float64Ieee754BinaryIeee754Function>(
            seed, args,
        )
    }
}

impl FastHashCombine<*const Float64Ieee754UnaryIeee754Function, *const Float64Ieee754UnaryIeee754Function> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const Float64Ieee754UnaryIeee754Function) -> Self {
        fast_hash_combine::<*const Float64Ieee754UnaryIeee754Function, *const Float64Ieee754UnaryIeee754Function>(
            seed, args,
        )
    }
}

impl FastHashCombine<*const Float64RoundKind, *const Float64RoundKind> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const Float64RoundKind) -> Self {
        fast_hash_combine::<*const Float64RoundKind, *const Float64RoundKind>(seed, args)
    }
}

impl FastHashCombine<*const NumberConversionMode, *const NumberConversionMode> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const NumberConversionMode) -> Self {
        fast_hash_combine::<*const NumberConversionMode, *const NumberConversionMode>(seed, args)
    }
}

impl FastHashCombine<*const StringEqualInputMode, *const StringEqualInputMode> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const StringEqualInputMode) -> Self {
        fast_hash_combine::<*const StringEqualInputMode, *const StringEqualInputMode>(seed, args)
    }
}

impl FastHashCombine<*mut DeoptimizeReason, DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut DeoptimizeReason) -> Self {
        fast_hash_combine::<*mut DeoptimizeReason, DeoptimizeReason>(seed, args)
    }
}

impl FastHashCombine<*mut ElementsKind, *mut ElementsKind> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut ElementsKind) -> Self {
        fast_hash_combine::<*mut ElementsKind, *mut ElementsKind>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<*mut ObjectConversion, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut ObjectConversion) -> Self {
        fast_hash_combine::<*mut ObjectConversion, T>(seed, args)
    }
}

impl FastHashCombine<*mut TypedArrayAccessMode, TypedArrayAccessMode> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut TypedArrayAccessMode) -> Self {
        fast_hash_combine::<*mut TypedArrayAccessMode, TypedArrayAccessMode>(seed, args)
    }
}

impl
    FastHashCombine<
        *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    > for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode) -> Self {
        fast_hash_combine::<
            *mut BuiltinStringPrototypeCharCodeOrCodePointAtMode,
            BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        >(seed, args)
    }
}

impl<T: Copy> FastHashCombine<*mut CheckType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut CheckType) -> Self {
        fast_hash_combine::<*mut CheckType, T>(seed, args)
    }
}

impl FastHashCombine<*mut Float64Ieee754BinaryIeee754Function, Float64Ieee754BinaryIeee754Function> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Float64Ieee754BinaryIeee754Function) -> Self {
        fast_hash_combine::<*mut Float64Ieee754BinaryIeee754Function, Float64Ieee754BinaryIeee754Function>(seed, args)
    }
}

impl FastHashCombine<*mut Float64Ieee754UnaryIeee754Function, Float64Ieee754UnaryIeee754Function> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Float64Ieee754UnaryIeee754Function) -> Self {
        fast_hash_combine::<*mut Float64Ieee754UnaryIeee754Function, Float64Ieee754UnaryIeee754Function>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<*mut Float64RoundKind, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Float64RoundKind) -> Self {
        fast_hash_combine::<*mut Float64RoundKind, T>(seed, args)
    }
}

impl<T: Copy> FastHashCombine<*mut LoadType, T> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut LoadType) -> Self {
        fast_hash_combine::<*mut LoadType, T>(seed, args)
    }
}

impl FastHashCombine<*mut NumberConversionMode, NumberConversionMode> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut NumberConversionMode) -> Self {
        fast_hash_combine::<*mut NumberConversionMode, NumberConversionMode>(seed, args)
    }
}

impl FastHashCombine<*mut StringEqualInputMode, StringEqualInputMode> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut StringEqualInputMode) -> Self {
        fast_hash_combine::<*mut StringEqualInputMode, StringEqualInputMode>(seed, args)
    }
}

impl FastHashCombine<*mut bool, bool> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut bool) -> Self { fast_hash_combine_bool_move(seed, args) }
}

impl FastHashCombine<*const bool, *const bool> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const bool) -> Self { fast_hash_combine_bool(seed, args) }
}

impl FastHashCombine_2<*const i32, *const DeoptimizeReason, *const i32, *const DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const i32, args_3: *const DeoptimizeReason) -> Self {
        fast_hash_combine_usize_i32(seed, args, args_3)
    }
}

impl FastHashCombine<*const u32, *const u32> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const u32) -> Self { fast_hash_combine_4(seed, args) }
}

impl FastHashCombine_2<*const Float64, *const DeoptimizeReason, *const Float64, *const DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const Float64, args_3: *const DeoptimizeReason) -> Self {
        fast_hash_combine_usize::<*const Float64, *const DeoptimizeReason, *const Float64, *const DeoptimizeReason>(
            seed, args, args_3,
        )
    }
}

impl<T: Copy> FastHashCombine_2<*const AssertCondition, *const T, *const AssertCondition, *const T> for usize
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const AssertCondition, args_3: *const T) -> Self {
        fast_hash_combine_usize::<*const AssertCondition, *const T, *const AssertCondition, *const T>(
            seed, args, args_3,
        )
    }
}

impl FastHashCombine_2<*mut Float64, *mut DeoptimizeReason, *mut Float64, *mut DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut Float64, args_3: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize::<*mut Float64, *mut DeoptimizeReason, *mut Float64, *mut DeoptimizeReason>(
            seed, args, args_3,
        )
    }
}

impl FastHashCombine_2<*mut AssertCondition, *mut DeoptimizeReason, *mut AssertCondition, *mut DeoptimizeReason>
    for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut AssertCondition, args_3: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize::<
            *mut AssertCondition,
            *mut DeoptimizeReason,
            *mut AssertCondition,
            *mut DeoptimizeReason,
        >(seed, args, args_3)
    }
}

impl<T: Copy> FastHashCombine_2<*mut AssertCondition, *mut T, AssertCondition, T> for usize
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut AssertCondition, args_3: *mut T) -> Self {
        fast_hash_combine_usize::<*mut AssertCondition, *mut T, AssertCondition, T>(seed, args, args_3)
    }
}

impl FastHashCombine_2<*const HeapObjectRef, *const DeoptimizeReason, *const HeapObjectRef, *const DeoptimizeReason>
    for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *const HeapObjectRef, args_3: *const DeoptimizeReason) -> Self {
        fast_hash_combine_usize_deoptimize_reason::<HeapObjectRef>(seed, args, args_3)
    }
}

impl
    FastHashCombine_2<
        *const InternalizedStringRef,
        *const DeoptimizeReason,
        *const InternalizedStringRef,
        *const DeoptimizeReason,
    > for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(
        seed: Self,
        args: *const InternalizedStringRef,
        args_3: *const DeoptimizeReason,
    ) -> Self {
        fast_hash_combine_usize_deoptimize_reason::<InternalizedStringRef>(seed, args, args_3)
    }
}

impl<T: Copy, Args1: Copy> FastHashCombine_2<*mut i32, *mut T, *mut i32, Args1> for usize
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut i32, args_3: *mut T) -> Self {
        fast_hash_combine_usize_i32_ref::<T, Args1>(seed, args, args_3)
    }
}

impl<Args0: Copy> FastHashCombine<*mut i32, Args0> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut i32) -> Self { fast_hash_combine_5::<Args0>(seed, args) }
}

impl<Args0: Copy> FastHashCombine<*mut u32, Args0> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut u32) -> Self { fast_hash_combine_6::<Args0>(seed, args) }
}

impl FastHashCombine_2<*mut HeapObjectRef, *mut DeoptimizeReason, *mut HeapObjectRef, *mut DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut HeapObjectRef, args_3: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize_2::<HeapObjectRef, DeoptimizeReason, *mut HeapObjectRef, *mut DeoptimizeReason>(
            seed, args, args_3,
        )
    }
}

impl FastHashCombine_2<*mut HeapObjectRef, *mut DeoptimizeReason, HeapObjectRef, DeoptimizeReason> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut HeapObjectRef, args_3: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize_2::<HeapObjectRef, DeoptimizeReason, HeapObjectRef, DeoptimizeReason>(
            seed, args, args_3,
        )
    }
}

impl
    FastHashCombine_2<
        *mut InternalizedStringRef,
        *mut DeoptimizeReason,
        *mut InternalizedStringRef,
        *mut DeoptimizeReason,
    > for usize
{
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut InternalizedStringRef, args_3: *mut DeoptimizeReason) -> Self {
        fast_hash_combine_usize_2::<
            InternalizedStringRef,
            DeoptimizeReason,
            *mut InternalizedStringRef,
            *mut DeoptimizeReason,
        >(seed, args, args_3)
    }
}

impl FastHashCombine_2<*mut JSTypedArrayRef, *mut ElementsKind, *mut JSTypedArrayRef, *mut ElementsKind> for usize {
    #[inline(always)]
    unsafe fn fast_hash_combine(seed: Self, args: *mut JSTypedArrayRef, args_3: *mut ElementsKind) -> Self {
        fast_hash_combine_usize_2::<JSTypedArrayRef, ElementsKind, *mut JSTypedArrayRef, *mut ElementsKind>(
            seed, args, args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashCombineClosure<Args0, Args1, T = Args0> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashCombineClosure_3<Args0, T = Args0> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashCombineClosureCheckType<Args0, Args1, T = Args1> {
    pub hash: *mut usize,
    pub args: T,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashCombineClosureNameRef<T> {
    pub hash: *mut usize,
    pub args: *mut T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, T> {
    pub hash: *mut usize,
    pub args: *mut T,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3, Args4, Args5)>,
}

impl<Args0: Copy, T: Copy> FastHashCombineClosure_3<Args0, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        T: HashValue_2<T>,
    {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<T>(*(*this).args));
    }
}

impl FastHashCombineClosure_3<bool, *mut bool> {
    #[inline]
    pub unsafe fn call_bool(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_2::<bool>(*(*this).args));
    }
}

impl<T: Copy> FastHashCombineClosure_3<*const T> {
    #[inline]
    pub unsafe fn call_2(this: *const Self)
    where
        T: HashValue_2<T>,
    {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<T>(*(*this).args));
    }
}

impl FastHashCombineClosure_3<*const bool> {
    #[inline]
    pub unsafe fn call_bool(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_2::<bool>(*(*this).args));
    }
}

impl FastHashCombineClosure<*const i32, *const DeoptimizeReason> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl<T: Copy, U: Copy, V: Copy> FastHashCombineClosure<*const T, *const U, *const V> {
    #[inline]
    pub unsafe fn call_2(this: *const Self)
    where
        V: HashValue_2<V>,
    {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<V>(*(*this).args));
    }
}

impl FastHashCombineClosure_3<*const u32> {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<u32>(*(*this).args));
    }
}

impl FastHashCombineClosure_3<*const ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn call_map_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_map_ref_zone_compact_set((*this).args));
    }
}

impl<T: Copy> FastHashCombineClosure<*const T, *const DeoptimizeReason> {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_4::<T>((*this).args));
    }
}

impl FastHashCombineClosure_3<*const NameRef> {
    #[inline]
    pub unsafe fn call_name_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_4::<NameRef>((*this).args));
    }
}

impl FastHashCombineClosureCheckType<*const CheckType, *const u16> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<InstanceType>(*(*this).args));
    }
}

impl FastHashCombineClosureCheckTypeInstanceType {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<CheckType>(*(*this).args));
    }
}

impl<Args0: Copy> FastHashCombineClosure_3<Args0, *mut i32> {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, T: Copy>
    FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, T>
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        T: HashValue_2<T>,
    {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<T>(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>
    FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, NodeType>
{
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<NodeType>(*(*this).args));
    }
}

impl<Args0: Copy>
    FastHashCombineClosure_2<Args0, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>, i32>
{
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>
    FastHashCombineClosure_2<Args0, Args1, Args2, Args3, Args4, Args5, PropertyKey>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_property_key(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> FastHashCombineClosure<Args0, Args1, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        T: HashValue_2<T>,
    {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<T>(*(*this).args));
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_4::<T>((*this).args));
    }
}

impl<Args1: Copy> FastHashCombineClosure<*mut i32, Args1> {
    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl FastHashCombineClosureU32_5 {
    #[inline]
    pub unsafe fn call_u32(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_2::<u32>(*(*this).args));
    }
}

impl<Args0: Copy> FastHashCombineClosure_3<Args0, *mut u32> {
    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<u32>(*(*this).args));
    }
}

impl FastHashCombineClosureMapRef {
    #[inline]
    pub unsafe fn call_map_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_map_ref_zone_compact_set((*this).args));
    }
}

impl<T: Copy> FastHashCombineClosureNameRef<T> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_4::<T>((*this).args));
    }
}

impl FastHashCombineClosureNameRef<CheckType> {
    #[inline]
    pub unsafe fn call_name_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<CheckType>(*(*this).args));
    }
}

impl FastHashCombineClosureNameRef<i32> {
    #[inline]
    pub unsafe fn call_name_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl FastHashCombineClosure_3<*mut NameRef> {
    #[inline]
    pub unsafe fn call_name_ref_ref(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_4::<NameRef>((*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> FastHashCombineClosure<Args0, Args1, *mut Register> {
    #[inline]
    pub unsafe fn call_7(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_register(*(*this).args));
    }
}

impl<Args0: Copy, Args1: Copy> FastHashCombineClosure<Args0, Args1, *mut NodeType> {
    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<NodeType>(*(*this).args));
    }
}

impl FastHashCombineClosureCheckType<CheckType, *mut u16> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value_3::<InstanceType>(*(*this).args));
    }
}

impl FastHashCombineClosureCheckTypeInstanceTypeRef {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_with_h(*(*this).hash, gvn_hash_value::<CheckType>(*(*this).args));
    }
}

pub type FastHashCombineClosureCheckTypeInstanceType =
    FastHashCombineClosureCheckType<*const CheckType, *const InstanceType, *const CheckType>;

pub type FastHashCombineClosureFloat64 =
    FastHashCombineClosure<*const Float64, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type FastHashCombineClosureInternalizedStringRef =
    FastHashCombineClosure<*const InternalizedStringRef, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type FastHashCombineClosureI32DeoptimizeReason =
    FastHashCombineClosure<*const i32, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type FastHashCombineClosureAssertConditionDeoptimizeReason =
    FastHashCombineClosure<*const AssertCondition, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type FastHashCombineClosureHeapObjectRef_3 =
    FastHashCombineClosure<*const HeapObjectRef, *const DeoptimizeReason, *const DeoptimizeReason>;

pub type FastHashCombineClosureAssertConditionAbortReason_3 =
    FastHashCombineClosure<*const AssertCondition, *const AbortReason, *const AbortReason>;

pub type FastHashCombineClosureHeapObjectRef_2 =
    FastHashCombineClosure<HeapObjectRef, DeoptimizeReason, *mut HeapObjectRef>;

pub type FastHashCombineClosureAssertConditionAbortReason_2 =
    FastHashCombineClosure<AssertCondition, AbortReason, *mut AssertCondition>;

pub type FastHashCombineClosureAssertConditionDeoptimizeReason_2 =
    FastHashCombineClosure<AssertCondition, DeoptimizeReason, *mut AssertCondition>;

pub type FastHashCombineClosureCheckTypeInstanceTypeRef =
    FastHashCombineClosureCheckType<CheckType, *mut InstanceType, *mut CheckType>;

pub type FastHashCombineClosureI32NodeType = FastHashCombineClosure_2<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    PropertyConstness,
>;

pub type FastHashCombineClosureI32RefNodeType_3 = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    PropertyConstness,
>;

pub type FastHashCombineClosureU32_2 = FastHashCombineClosure_2<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    PropertyConstness,
>;

pub type FastHashCombineClosureHeapObjectRef =
    FastHashCombineClosure<HeapObjectRef, DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureI32RefDeoptimizeReason =
    FastHashCombineClosure<*mut i32, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureAssertConditionRef =
    FastHashCombineClosure<*mut AssertCondition, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureAssertConditionDeoptimizeReason_3 =
    FastHashCombineClosure<AssertCondition, DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureFloat64Ref =
    FastHashCombineClosure<*mut Float64, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureInternalizedStringRefRef =
    FastHashCombineClosure<*mut InternalizedStringRef, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureHeapObjectRefRef =
    FastHashCombineClosure<*mut HeapObjectRef, *mut DeoptimizeReason, *mut DeoptimizeReason>;

pub type FastHashCombineClosureJSTypedArrayRef =
    FastHashCombineClosure<*mut JSTypedArrayRef, *mut ElementsKind, *mut ElementsKind>;

pub type FastHashCombineClosureRegisterRef = FastHashCombineClosure<*mut Register, *mut NodeType, *mut NodeType>;

pub type FastHashCombineClosureI32NodeType_2 = FastHashCombineClosure_2<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    NodeType,
>;

pub type FastHashCombineClosureI32RefNodeType_5 = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    NodeType,
>;

pub type FastHashCombineClosureRegister_2 = FastHashCombineClosure<Register, NodeType, *mut NodeType>;

pub type FastHashCombineClosureU32_5 = FastHashCombineClosure_2<
    *mut u32,
    *mut u32,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    u32,
>;

pub type FastHashCombineClosureMapRef = FastHashCombineClosure_3<ZoneCompactSet<MapRef>, *mut ZoneCompactSet<MapRef>>;

pub type FastHashCombineClosureU32 = FastHashCombineClosure_2<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type FastHashCombineClosureI32NodeType_5 = FastHashCombineClosure_2<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type FastHashCombineClosureI32RefNodeType_6 = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    OptionalRef<MapRef>,
>;

pub type FastHashCombineClosureRegister = FastHashCombineClosure<Register, NodeType, *mut Register>;

pub type FastHashCombineClosureI32RefNodeType = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    PropertyKey,
>;

pub type FastHashCombineClosureU32_4 = FastHashCombineClosure_2<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    PropertyKey,
>;

pub type FastHashCombineClosureI32NodeType_6 = FastHashCombineClosure_2<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    PropertyKey,
>;

pub type FastHashCombineClosureAssertConditionAbortReason =
    FastHashCombineClosure<AssertCondition, AbortReason, *mut AbortReason>;

pub type FastHashCombineClosureI32RefMaybeAssignedFlagRef =
    FastHashCombineClosure<*mut i32, *mut MaybeAssignedFlag, *mut MaybeAssignedFlag>;

pub type FastHashCombineClosureI32RefMaybeAssignedFlag =
    FastHashCombineClosure<*mut i32, MaybeAssignedFlag, *mut MaybeAssignedFlag>;

pub type FastHashCombineClosureI32NodeType_3 = FastHashCombineClosure_2<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    IsArrayLength,
>;

pub type FastHashCombineClosureU32_3 = FastHashCombineClosure_2<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    IsArrayLength,
>;

pub type FastHashCombineClosureI32RefNodeType_4 = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    IsArrayLength,
>;

pub type FastHashCombineClosureI32RefNodeType_2 = FastHashCombineClosure_2<
    *mut i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    i32,
>;

pub type FastHashCombineClosureI32NodeType_4 =
    FastHashCombineClosure_2<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>, i32>;

pub trait Call_6: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_5: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_4: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_7: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl<Args0: Copy, T: Copy> Call_6 for FastHashCombineClosure_3<Args0, *mut T>
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosure_3::<Args0, *mut T>::call(this) }
}

impl<T: Copy> Call_6 for FastHashCombineClosure_3<*const T>
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { <FastHashCombineClosure_3<*const T>>::call_2(this) }
}

impl<T: Copy, U: Copy, V: Copy> Call_5 for FastHashCombineClosure<*const T, *const U, *const V>
where
    V: HashValue_2<V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosure::<*const T, *const U, *const V>::call_2(this) }
}

impl Call_4 for FastHashCombineClosureCheckType<*const CheckType, *const u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { <FastHashCombineClosureCheckType<*const CheckType, *const u16>>::call(this) }
}

impl Call_7 for FastHashCombineClosureCheckTypeInstanceType {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosureCheckTypeInstanceType::call(this) }
}

impl<Args0: Copy> Call
    for FastHashCombineClosure_2<
        Args0,
        NodeType,
        PropertyConstness,
        PropertyKey,
        IsArrayLength,
        OptionalRef<MapRef>,
        i32,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        FastHashCombineClosure_2::<
            Args0,
            NodeType,
            PropertyConstness,
            PropertyKey,
            IsArrayLength,
            OptionalRef<MapRef>,
            i32,
        >::call_4(this)
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> Call_5 for FastHashCombineClosure<Args0, Args1, *mut T>
where
    T: HashValue_2<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosure::<Args0, Args1, *mut T>::call(this) }
}

impl Call for FastHashCombineClosureU32_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosureU32_5::call_u32(this) }
}

impl Call_4 for FastHashCombineClosureCheckType<CheckType, *mut u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { <FastHashCombineClosureCheckType<CheckType, *mut u16>>::call(this) }
}

impl Call_7 for FastHashCombineClosureCheckTypeInstanceTypeRef {
    #[inline(always)]
    unsafe fn call(this: *const Self) { FastHashCombineClosureCheckTypeInstanceTypeRef::call(this) }
}

pub unsafe fn fast_hash_combine_with_inputs<T: Copy>(seed: usize, inputs: *mut T) -> usize
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
{
    let mut hash = seed;
    for inp in rt::each(<T as Begin<*mut ValueNode>>::begin(inputs).__i, <T as End<*mut ValueNode>>::end(inputs).__i) {
        hash = fast_hash_combine_with_h(hash, hash_value_v::<ValueNode>(*inp));
    }
    hash
}

/// Canonicalizes the input order of a commutative node so that `a op b` and
/// `b op a` hash and compare equal. A no-op for non-commutative nodes.
pub unsafe fn canonicalize_commutative(inputs: *mut array<*mut ValueNode, 2>) {
    if (is_constant_node(NodeBase::opcode(&raw const (**array::<*mut ValueNode, 2>::index(inputs, 0)).base.base))
        || *array::<*mut ValueNode, 2>::index(inputs, 0) > *array::<*mut ValueNode, 2>::index(inputs, 1))
        && !is_constant_node(NodeBase::opcode(&raw const (**array::<*mut ValueNode, 2>::index(inputs, 1)).base.base))
    {
        swap_ref::<*mut ValueNode>(
            array::<*mut ValueNode, 2>::index(inputs, 0),
            array::<*mut ValueNode, 2>::index(inputs, 1),
        );
    }
}

/// Hashes an already-constructed node the same way
/// MaglevReducer::AddNewNodeOrGetEquivalent hashes the same node at emission
/// time. `inputs` must already be canonicalized (see CanonicalizeCommutative).
pub unsafe fn hash_node<NodeT: Copy, T: Copy, const N: u16>(node: *const NodeT, inputs: *mut T) -> u32
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
{
    fast_hash_combine_with_inputs::<T>(
        apply_tuple_3::<*mut HashNodeClosure<NodeT>, usize, HashNodeClosure<NodeT>, N>(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: std::marker::PhantomData },
            NodeBase::options(node as *const NodeBase),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_2<NodeT: Copy, T: Copy, U: Copy, const N: u16>(node: *const NodeT, inputs: *mut T) -> u32
where
    T: Begin<*mut ValueNode> + End<*mut ValueNode>,
    *mut HashNodeClosure<NodeT>: Apply_3<U, usize, U, N>,
    NodeT: Options<U>,
{
    fast_hash_combine_with_inputs::<T>(
        <*mut HashNodeClosure<NodeT> as Apply_3<U, usize, U, N>>::apply(
            &mut HashNodeClosure::<NodeT> { _empty: 0, _of: std::marker::PhantomData },
            &mut <NodeT as Options<U>>::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_float64_to_silenced_float64(
    node: *const Float64ToSilencedFloat64,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs::<array<*mut ValueNode, 1>>(
        apply_tuple_3::<
            *mut HashNodeClosure<Float64ToSilencedFloat64>,
            usize,
            HashNodeClosure<Float64ToSilencedFloat64>,
            { NodeBase::OPCODE_OF_FLOAT64_TO_SILENCED_FLOAT64 as u16 },
        >(
            &mut HashNodeClosure::<Float64ToSilencedFloat64> { _empty: 0, _of: std::marker::PhantomData },
            Float64ToSilencedFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn hash_node_throw_reference_error_if_tdz_hole(
    node: *const ThrowReferenceErrorIfTdzHole,
    inputs: *mut array<*mut ValueNode, 1>,
) -> u32 {
    fast_hash_combine_with_inputs::<array<*mut ValueNode, 1>>(
        apply_hash_node_closure(
            &mut HashNodeClosure::<ThrowReferenceErrorIfTdzHole> { _empty: 0, _of: std::marker::PhantomData },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        ),
        inputs,
    ) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNodeClosure<NodeT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> HashNodeClosure<NodeT> {
    #[inline]
    pub unsafe fn call<const N: u16>(this: *const Self) -> usize {
        fast_hash_combine_2(hash_value_v_opcode(Opcode::opcode(N)))
    }

    #[inline]
    pub unsafe fn call_2<opts_auto0: Copy, opts_auto1: Copy, const N: u16>(
        this: *const Self,
        opts: *const opts_auto0,
        opts_2: *const opts_auto1,
    ) -> usize
    where
        usize: FastHashCombine_2<*const opts_auto0, *const opts_auto1, *const opts_auto0, *const opts_auto1>,
    {
        <usize as FastHashCombine_2<*const opts_auto0, *const opts_auto1, *const opts_auto0, *const opts_auto1>>::fast_hash_combine(hash_value_v_opcode(Opcode::opcode(N)), opts, opts_2)
    }

    #[inline]
    pub unsafe fn call_3<opts_auto0: Copy, const N: u16>(this: *const Self, opts: *const opts_auto0) -> usize
    where
        usize: FastHashCombine<*const opts_auto0, *const opts_auto0>,
    {
        <usize as FastHashCombine<*const opts_auto0, *const opts_auto0>>::fast_hash_combine(
            hash_value_v_opcode(Opcode::opcode(N)),
            opts,
        )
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
        fast_hash_combine_check_type::<*const CheckType, *const InstanceType, *const CheckType>(
            hash_value_v_opcode(NodeBase::OPCODE_OF_CHECK_INSTANCE_TYPE),
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl HashNodeClosure<ThrowReferenceErrorIfTdzHole> {
    #[inline]
    pub unsafe fn call_throw_reference_error_if_tdz_hole(this: *const Self, opts: *const NameRef) -> usize {
        fast_hash_combine_name_ref(hash_value_v_opcode(NodeBase::OPCODE_OF_THROW_REFERENCE_ERROR_IF_TDZ_HOLE), opts)
    }
}

pub trait Call_2<T, U, V, const N: u16>: Sized {
    unsafe fn call(this: *const Self, opts: *const T, opts_2: *const U) -> V;
}

pub trait Call_3<T>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> T;
}

impl<NodeT: Copy, const N: u16> selftest_selection::Call<usize, N> for HashNodeClosure<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> usize { HashNodeClosure::<NodeT>::call::<N>(this) }
}

impl<opts_auto0: Copy, opts_auto1: Copy, NodeT: Copy, const N: u16> Call_2<opts_auto0, opts_auto1, usize, N>
    for HashNodeClosure<NodeT>
where
    usize: FastHashCombine_2<*const opts_auto0, *const opts_auto1, *const opts_auto0, *const opts_auto1>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0, opts_2: *const opts_auto1) -> usize {
        HashNodeClosure::<NodeT>::call_2::<opts_auto0, opts_auto1, N>(this, opts, opts_2)
    }
}

impl<opts_auto0: Copy, NodeT: Copy, const N: u16> isolate::Call<opts_auto0, usize, N> for HashNodeClosure<NodeT>
where
    usize: FastHashCombine<*const opts_auto0, *const opts_auto0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, opts: *const opts_auto0) -> usize {
        HashNodeClosure::<NodeT>::call_3::<opts_auto0, N>(this, opts)
    }
}

impl Call_3<usize> for HashNodeClosure<CheckInstanceType> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> usize {
        HashNodeClosure::<CheckInstanceType>::call_instance_type(this, opts, opts_2, opts_3)
    }
}
