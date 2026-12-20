// Copyright 2022 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/common_policy_traits.rs, or alone.

use super::*;

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn transfer_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::transfer_impl_zone_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_allocator(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::transfer_impl_allocator_2(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        FlatHashMapPolicy::<T, U>::transfer_zone_allocator(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator_2(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> false_type
    where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        FlatHashMapPolicy::<T, U>::transfer_allocator_2(alloc_, new_slot, old_slot)
    }
}

impl<Policy: Copy> common_policy_traits<Policy> {
    #[inline]
    pub unsafe fn construct_tuple<Alloc: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Args1: Copy, Args2: Copy>(
        alloc_: *mut Alloc,
        slot: *mut T,
        args: U,
        args_2: V,
        args_3: W,
    ) where
        X: ConstructAllocateOp<Alloc, T, U, V, W, Args1, Args2>,
    {
        <X as ConstructAllocateOp<Alloc, T, U, V, W, Args1, Args2>>::construct(alloc_, slot, args, args_2, args_3);
    }
}

pub trait ConstructAllocateOp<Allocator, T, U, V, W, Args1, Args2>: Sized {
    unsafe fn construct(alloc_: *mut Allocator, slot: *mut T, args: U, args_2: V, args_3: W);
}
