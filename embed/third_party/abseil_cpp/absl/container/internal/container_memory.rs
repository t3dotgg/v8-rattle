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
use crate::lib::memory::DestroyAt;

impl<K: Copy, V: Copy> map_slot_policy<K, V> {
    #[inline]
    pub unsafe fn destroy<const N: u32>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Dtor<(), (), (), 0, 0, N>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<allocator<pair<K, V>>>::destroy::<pair<K, V>, (), N>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::<allocator<pair<K, V>>>::destroy::<_, (), N>(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }
}

impl<T: Copy> map_slot_policy<*mut Isolate, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_allocator_ptr<U: Copy>(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> false_type
    where
        *mut T: DestroyAt<(), 0>,
    {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::destroy_pair_4::<*mut Isolate, T>(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits::destroy_pair_4(*alloc_, &raw mut (*slot).value);
        }
        is_destruction_trivial()
    }
}

impl<U: Copy, T: Copy> Destroy<allocator<U>, map_slot_type<*mut Isolate, vector<T, allocator<T>>>>
    for map_slot_policy<*mut Isolate, vector<T, allocator<T>>>
where
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn destroy(
        alloc_: *mut allocator<U>,
        slot: *mut map_slot_type<*mut Isolate, vector<T, allocator<T>>>,
    ) -> false_type {
        map_slot_policy::<*mut Isolate, vector<T, allocator<T>>>::destroy_allocator_ptr::<U>(alloc_, slot)
    }
}
