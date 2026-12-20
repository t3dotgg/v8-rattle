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

use crate::lib::memory::{AllocatorStringDictionaryEntry, allocator};
use crate::lib::string::basic_string;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::PairStringBasicStringConstMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyString};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    CommonPolicyTraitsI8, CommonPolicyTraitsRank0, CommonPolicyTraitsRank0String, CommonPolicyTraitsRank2,
    common_policy_traits,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl CommonPolicyTraitsI8 {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_string_string_ref(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        FlatHashSetPolicy::<basic_string<i8>>::construct_string_string_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_string_string_basic_string(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        FlatHashSetPolicy::<basic_string<i8>>::construct_string_string_basic_string(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator_string_allocator(
        alloc_: *mut allocator<basic_string<i8>>,
        new_slot: *mut basic_string<i8>,
        old_slot: *mut basic_string<i8>,
        p4: CommonPolicyTraitsRank0String,
    ) {
        Self::construct_string_string_basic_string(
            alloc_,
            new_slot,
            Self::element::<basic_string<i8>, basic_string<i8>, FlatHashSetPolicy<basic_string<i8>>>(old_slot),
        );
        Self::destroy::<allocator<basic_string<i8>>, basic_string<i8>>(alloc_, old_slot);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn construct_u8(alloc_: *mut allocator<u8>, slot: *mut u8, args: i8) {
        FlatHashSetPolicy::<u8>::construct_u8(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn construct_u32_allocator(alloc_: *mut allocator<u32>, slot: *mut u32, args: i32) {
        FlatHashSetPolicy::<u32>::construct_u32(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashMapPolicyMoveOnlyAny> {
    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_string(
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        slot: *mut MapSlotTypeMoveOnlyAny,
    ) -> integral_constant<bool> {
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
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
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
        alloc_: *mut allocator<PairStringBasicStringConstMoveOnlyAny>,
        new_slot: *mut MapSlotTypeMoveOnlyAny,
        old_slot: *mut MapSlotTypeMoveOnlyAny,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicyMoveOnlyAny>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicyMoveOnlyAny::transfer_string_basic_string(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashSetPolicyString> {
    #[inline]
    pub unsafe fn transfer_impl_allocator_string_dictionary_entry_allocator(
        alloc_: *mut AllocatorStringDictionaryEntry,
        new_slot: *mut DictionaryEntry<basic_string<i8>>,
        old_slot: *mut DictionaryEntry<basic_string<i8>>,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicyString>,
    ) {
        Self::construct_dictionary_entry_allocator::<*mut DictionaryEntry<basic_string<i8>>>(
            alloc_,
            new_slot,
            Self::element::<
                DictionaryEntry<basic_string<i8>>,
                DictionaryEntry<basic_string<i8>>,
                FlatHashSetPolicyString,
            >(old_slot),
        );
        Self::destroy::<AllocatorStringDictionaryEntry, DictionaryEntry<basic_string<i8>>>(alloc_, old_slot);
    }
}
