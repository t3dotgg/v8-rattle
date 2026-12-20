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
// File: flat_hash_set.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_set<T>` is an unordered associative container designed to
// be a more efficient replacement for `std::unordered_set`. Like
// `unordered_set`, search, insertion, and deletion of set elements can be done
// as an `O(1)` operation. However, `flat_hash_set` (and other unordered
// associative containers known as the collection of Abseil "Swiss tables")
// contain other optimizations that result in both memory and computation
// advantages.
//
// In most cases, your default choice for a hash set should be a set of type
// `flat_hash_set`.
//
// `flat_hash_set` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_set.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/flat_hash_set.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;

impl<T: Copy> FlatHashSetPolicy<T> {
    /// Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy(alloc_: *mut allocator<T>, slot: *mut T) -> false_type
    where
        *mut T: DestroyAt<(), 0>,
    {
        allocator_traits::<allocator<T>>::destroy::<_, (), 0>(*alloc_, slot);
        is_destruction_trivial()
    }
}

impl<T: Copy> flat_hash_map::Destroy<allocator<T>, T> for FlatHashSetPolicy<T>
where
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut allocator<T>, slot: *mut T) -> false_type {
        FlatHashSetPolicy::<T>::destroy(alloc_, slot)
    }
}
