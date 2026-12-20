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
// -----------------------------------------------------------------------------
// File: flat_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `flat_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`.
//
// `flat_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_map.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/flat_hash_map.rs, or alone.

use super::*;

impl<K: Copy, V: Copy> FlatHashMapPolicy<K, V> {
    #[inline]
    pub unsafe fn construct_piecewise_construct_t<Allocator: Copy, Args1: Copy, Args2: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) where
        map_slot_policy<K, V>: ConstructBasicBlock<Allocator, K, V, Args1, Args2>,
    {
        <map_slot_policy<K, V> as ConstructBasicBlock<Allocator, K, V, Args1, Args2>>::construct(
            alloc_, slot, args, args_2, args_3,
        );
    }

    #[inline]
    pub unsafe fn transfer_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        pair<K, V>: ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        map_slot_policy::<K, V>::transfer_pair_zone_allocator(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_allocator_2(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        pair<K, V>: ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), ()>,
        V: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        map_slot_policy::<K, V>::transfer(alloc_, new_slot, old_slot)
    }
}

pub trait ConstructBasicBlock<Allocator, K, V, Args1, Args2>: Sized {
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    );
}

impl<Allocator: Copy, K: Copy, V: Copy, Args1: Copy, Args2: Copy>
    ConstructAllocateOp<
        Allocator,
        map_slot_type<K, V>,
        *const piecewise_construct_t,
        *mut Args1,
        *mut Args2,
        Args1,
        Args2,
    > for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: ConstructBasicBlock<Allocator, K, V, Args1, Args2>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) {
        FlatHashMapPolicy::<K, V>::construct_piecewise_construct_t::<Allocator, Args1, Args2>(
            alloc_, slot, args, args_2, args_3,
        )
    }
}
