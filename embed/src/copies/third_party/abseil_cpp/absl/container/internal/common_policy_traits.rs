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
// What libv8.so has in another form than src/copies/third_party/abseil_cpp/absl/container/internal/common_policy_traits.rs, or alone.

use super::*;

impl CommonPolicyTraitsU8 {
    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_u32_map_slot_policy(
        alloc_: *mut AllocatorU32,
        new_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        old_slot: *mut map_slot_type<u32, SmallVector<u8, 8>>,
        p4: CommonPolicyTraitsRank2U8,
    ) -> false_type {
        map_slot_policy::<u32, SmallVector<u8, 8>>::transfer(alloc_, new_slot, old_slot)
    }
}
