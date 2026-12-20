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
// From third_party/abseil-cpp/absl/container/internal/common.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/common.rs, or alone.

use super::*;

impl<T: Copy> node_handle_base<T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: transfer_tag_t<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>,
        a: allocator<pair<i32, T>>,
        s: *mut map_slot_type<i32, T>,
    ) where
        T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0>,
    {
        (*this).alloc_ = optional::<allocator<pair<i32, T>>>::from_v_2(a);
        *(&raw mut (*this).slot_space as *mut [u8; 48]) = [0; 48];
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::transfer_allocator(Self::alloc(this), Self::slot(this), s);
    }
}
