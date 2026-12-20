// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/container_memory.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/container_memory.rs, or alone.

use super::*;
use crate::include::v8_maybe;

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_ref<F: Copy, T: Copy, U: Copy>(f: *mut F, arg: *mut T) -> U
where
    F: CallWithArgs<T, T, U, *mut T, (), (), (), (), (), ()>,
{
    let key = arg as *const T;
    <F as CallWithArgs<T, T, U, *mut T, (), (), (), (), (), ()>>::call(f, *key, arg)
}

pub unsafe fn decompose_value<
    F: Copy,
    T: Copy,
    U: Copy,
    Arg: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    f: *mut F,
    arg: *mut T,
) -> U
where
    F: CallWithArgs<*const T, T, U, Arg, V, W, X, Y, Z, T2>,
{
    let key = arg as *const T;
    <F as CallWithArgs<*const T, T, U, Arg, V, W, X, Y, Z, T2>>::call(f, key, arg)
}

pub trait CallWithArgs<T, U, V, Args0, W, X, Y, Z, T2, T2_2>: Sized {
    unsafe fn call(this: *const Self, key: T, args: *mut U) -> V;
}

impl<T: Copy, U: Copy, F: Copy> DecomposeValue<*mut T, U, F, *mut T, (), (), (), ()> for *mut F
where
    F: CallWithArgs<T, T, U, *mut T, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn decompose_value(f: Self, arg: *mut T) -> U { decompose_value_ref::<F, T, U>(f, arg) }
}

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn construct_ptr_allocator(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) where
        V: v8_maybe::New,
    {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_7::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple_1<*const K>,
                tuple_0,
                *const piecewise_construct_t,
                tuple_1<*const K>,
                tuple_0,
                *const K,
                0,
            >(*alloc_, (*slot).mutable_value(), *args, *args_2, *args_3);
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_7::<
                allocator<pair<K, V>>,
                pair<K, V>,
                piecewise_construct_t,
                tuple_1<*const K>,
                tuple_0,
                *const piecewise_construct_t,
                tuple_1<*const K>,
                tuple_0,
                *const K,
                0,
            >(*alloc_, &raw mut (*slot).value, *args, *args_2, *args_3);
        }
    }

    #[inline]
    pub unsafe fn transfer_pair_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        pair<K, V>: ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<K, V>>>::construct_ref_5::<
                *mut ZoneAllocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        is_relocatable
    }

    #[inline]
    pub unsafe fn transfer(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        pair<K, V>: ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>,
        V: Destroy<(), (), (), 0, 0, 0>,
    {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<K, V>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<K, V>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_5::<
                allocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::construct_ref_5::<
                allocator<pair<K, V>>,
                pair<K, V>,
                *mut pair<K, V>,
                0,
            >(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy::<0>(alloc_, old_slot);
        is_relocatable
    }
}

rt::forward!(map_slot_policy<*const AllocateOp, *const AllocateOp> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, *const AllocateOp, *const AllocateOp, tuple_1_2<*mut *const AllocateOp>, tuple_0>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>, slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = map_slot_policy::<*const AllocateOp, *const AllocateOp>::construct_ptr);

rt::forward!(map_slot_policy<*const AllocateOp, u32> as ConstructBasicBlock<ZoneAllocator<pair<*const AllocateOp, u32>>, *const AllocateOp, u32, tuple_1_2<*mut *const AllocateOp>, tuple_0>: construct(alloc_: *mut ZoneAllocator<pair<*const AllocateOp, u32>>, slot: *mut map_slot_type<*const AllocateOp, u32>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *const AllocateOp>, args_3: *mut tuple_0) = map_slot_policy::<*const AllocateOp, u32>::construct_ptr);

impl<K: Copy, V: Copy> ConstructBasicBlock<allocator<pair<K, V>>, K, V, tuple_1<*const K>, tuple_0>
    for map_slot_policy<K, V>
where
    V: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<K, V>::construct_ptr_allocator(alloc_, slot, args, args_2, args_3)
    }
}

impl<K: Copy, T: Copy> ConstructBasicBlock<ZoneAllocator<pair<K, *mut T>>, K, *mut T, tuple_1<*const K>, tuple_0>
    for map_slot_policy<K, *mut T>
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<K, *mut T>>,
        slot: *mut map_slot_type<K, *mut T>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const K>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<K, *mut T>::construct_ptr_zone_allocator_2(alloc_, slot, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy>
    ConstructBasicBlock<ZoneAllocator<pair<*mut T, *mut U>>, *mut T, *mut U, tuple_1_2<*mut *mut T>, tuple_0>
    for map_slot_policy<*mut T, *mut U>
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut *mut T>,
        args_3: *mut tuple_0,
    ) {
        map_slot_policy::<*mut T, *mut U>::construct_ptr(alloc_, slot, args, args_2, args_3)
    }
}

rt::forward!(map_slot_policy<*mut InlinedAllocation, CandidateStatus> as ConstructBasicBlock<ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, *mut InlinedAllocation, CandidateStatus, tuple_1_2<*mut *mut InlinedAllocation>, tuple_0>: construct(alloc_: *mut ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>, slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>, args: *const piecewise_construct_t, args_2: *mut tuple_1_2<*mut *mut InlinedAllocation>, args_3: *mut tuple_0) = map_slot_policy::<*mut InlinedAllocation, CandidateStatus>::construct_ptr);

impl<T: Copy> CallWithArgs<*const T, *const T, usize, *mut *const T, (), (), (), (), (), ()>
    for HashElement<HashEqHash<*const T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *const T, p2: *mut *const T) -> usize {
        HashElement::<HashEqHash<*const T>, true, 0>::call_ptr_ref(this, key, p2)
    }
}

impl<T: Copy> CallWithArgs<*mut T, *mut T, usize, *mut *mut T, (), (), (), (), (), ()>
    for HashElement<HashEqHash<*mut T>, true, 0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: *mut T, p2: *mut *mut T) -> usize {
        HashElement::<HashEqHash<*mut T>, true, 0>::call_ptr_ref(this, key, p2)
    }
}

impl<T: Copy, K: Copy> CallWithArgs<T, K, usize, *mut K, (), (), (), (), (), ()> for HashElement<Hash<K>, true, 0>
where
    MixingHashState: HashWithSeed_2<T, K>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, key: T, p2: *mut K) -> usize {
        HashElement::<Hash<K>, true, 0>::call_ref::<T>(this, key, p2)
    }
}

impl<T: Copy> CallWithArgs<*const T, *const T, bool, *mut *const T, (), (), (), (), (), ()>
    for EqualElement<*const T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*const T, HashEqEq<*const T>>>::call_ptr_ref(this, lhs, p2)
    }
}

impl<T: Copy> CallWithArgs<*const T, *const T, bool, *mut *const T, (), (), (), (), (), ()>
    for EqualElement<*mut T, HashEqEq<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const T, p2: *mut *const T) -> bool {
        <EqualElement<*mut T, HashEqEq<*const T>>>::call_ptr_ref(this, lhs, p2)
    }
}

impl<U: Copy, T: Copy> CallWithArgs<*mut U, *mut U, bool, *mut *mut U, (), (), (), (), (), ()>
    for EqualElement<*mut T, HashEqEq<*mut U>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *mut U, p2: *mut *mut U) -> bool {
        <EqualElement<*mut T, HashEqEq<*mut U>>>::call_ptr_ref(this, lhs, p2)
    }
}

rt::forward!(EqualElement<i32, equal_to<i32>> as CallWithArgs<i32, i32, bool, *mut i32, (), (), (), (), (), ()>: call(this: *const Self, lhs: i32, p2: *mut i32) -> bool = <EqualElement<i32, equal_to<i32>>>::call_i32);

rt::forward!(EqualElement<u32, equal_to<u32>> as CallWithArgs<u32, u32, bool, *mut u32, (), (), (), (), (), ()>: call(this: *const Self, lhs: u32, p2: *mut u32) -> bool = <EqualElement<u32, equal_to<u32>>>::call_u32);

rt::forward!(EqualElementNone as CallWithArgs<V<None_>, V<None_>, bool, *mut V<None_>, (), (), (), (), (), ()>: call(this: *const Self, lhs: V<None_>, p2: *mut V<None_>) -> bool = Self::call);
