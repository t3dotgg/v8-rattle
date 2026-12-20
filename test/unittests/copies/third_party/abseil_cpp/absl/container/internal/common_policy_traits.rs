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

use crate::lib::memory::{AllocatorU8DictionaryEntry, allocator};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairStringBasicStringMoveOnlyAny, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyU8};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsRank2, common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl common_policy_traits<FlatHashMapPolicyMoveOnlyAny> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_string_view(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1_2<*mut string_view>,
        args_3: *mut tuple_0,
    ) {
        FlatHashMapPolicyMoveOnlyAny::construct_string(alloc_, slot, args, args_2, args_3);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_string(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> false_type {
        FlatHashMapPolicyMoveOnlyAny::destroy_move_only_any(alloc_, slot)
    }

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
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
    ) {
        Self::transfer_impl_string_flat_hash_map_policy(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicyMoveOnlyAny> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_string_flat_hash_map_policy(
        alloc_: *mut allocator<PairStringBasicStringMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicyMoveOnlyAny>,
    ) -> false_type {
        FlatHashMapPolicyMoveOnlyAny::transfer_string_basic_string(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashSetPolicyU8> {
    #[inline]
    pub unsafe fn construct_u8_vector(
        alloc_: *mut AllocatorU8DictionaryEntry,
        slot: *mut DictionaryEntry<vector<u8, allocator<u8>>>,
        args: *const DictionaryEntry<vector<u8, allocator<u8>>>,
    ) {
        FlatHashSetPolicyU8::construct_u8_vector(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashSetPolicy<string>> {
    #[inline]
    pub unsafe fn construct_string(alloc_: *mut allocator<string>, slot: *mut string, args: *mut string) {
        FlatHashSetPolicy::<string>::construct_string(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn construct_u8_flat_hash_set_policy(alloc_: *mut allocator<u8>, slot: *mut u8, args: i8) {
        FlatHashSetPolicy::<u8>::construct_u8_allocator(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn construct_u32_flat_hash_set_policy(alloc_: *mut allocator<u32>, slot: *mut u32, args: i32) {
        FlatHashSetPolicy::<u32>::construct_u32(alloc_, slot, args);
    }
}
