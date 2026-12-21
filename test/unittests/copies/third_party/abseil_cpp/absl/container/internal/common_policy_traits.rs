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

use std::marker::PhantomData;
use crate::lib::memory::allocator;
use crate::lib::type_traits::false_type;
use crate::lib::utility::PairStringBasicStringMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsRank2, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
use rt::{Place as _, Ptr, Text as _};

impl common_policy_traits<FlatHashMapPolicyMoveOnlyAny> {
    /// Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    /// allocator inside `old_slot` to `new_slot` can be transferred.
    ///
    /// OPTIONAL: defaults to:
    ///
    ///     clone(new_slot, std::move(*old_slot));
    ///     destroy(old_slot);
    ///
    /// PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    /// POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    ///                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_string_flat_hash_map_policy(
        alloc_: Ptr<allocator<PairStringBasicStringMoveOnlyAny>>,
        new_slot: Ptr<MapSlotTypeMoveOnlyAny>,
        old_slot: Ptr<MapSlotTypeMoveOnlyAny>,
    ) {
        Self::transfer_impl_string_flat_hash_map_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicyMoveOnlyAny> { _empty: 0, _of: PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_string_flat_hash_map_policy(
        alloc_: Ptr<allocator<PairStringBasicStringMoveOnlyAny>>,
        new_slot: Ptr<MapSlotTypeMoveOnlyAny>,
        old_slot: Ptr<MapSlotTypeMoveOnlyAny>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicyMoveOnlyAny>,
    ) -> false_type {
        FlatHashMapPolicyMoveOnlyAny::transfer_string_basic_string(alloc_, new_slot, old_slot)
    }
}
