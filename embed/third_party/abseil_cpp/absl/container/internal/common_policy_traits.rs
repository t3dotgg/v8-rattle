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
use crate::lib::memory::DestroyAt;

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn transfer_ptr(alloc_: *mut allocator<T>, new_slot: *mut T, old_slot: *mut T)
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        *mut T: DestroyAt<(), 0>,
    {
        Self::transfer_impl_allocator(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank0::<FlatHashSetPolicy<T>> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator(
        alloc_: *mut allocator<T>,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<T>>,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        *mut T: DestroyAt<(), 0>,
    {
        Self::construct_allocator::<*mut T>(alloc_, new_slot, Self::element::<_, T, FlatHashSetPolicy<T>>(old_slot));
        Self::destroy(alloc_, old_slot);
    }
}
