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

use crate::lib::__memory::allocator::{allocator, allocator_84fc, allocator_DictionaryEntry_string};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair_const_string_f1fd, pair_const_string_pair_fn_fn};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_ASTNode_ptr, vector_JsType};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50, tuple_fn_ref_fn_ref};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_string_pair_fn_fn, FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_602a, common_policy_traits_602a_Rank2, common_policy_traits_9307,
    common_policy_traits_FlatHashSetPolicy_string, common_policy_traits_FlatHashSetPolicy_string_Rank0,
    common_policy_traits_Rank0, common_policy_traits_Rank2,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_string_pair_fn_fn, map_slot_type_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl common_policy_traits<FlatHashMapPolicy_string_pair_fn_fn> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_5272(
        alloc_: *mut allocator<pair_const_string_pair_fn_fn>,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        FlatHashMapPolicy_string_pair_fn_fn::construct_dd9b(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny> {
    #[inline]
    pub unsafe fn construct_6a0a(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_view_ref_c4d50,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::construct_8c13(alloc_, slot, args, args_4, args_5);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_c579(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::destroy_b0fe(alloc_, slot)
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
    pub unsafe fn transfer_ba49(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) {
        Self::transfer_impl_fc53(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_fc53(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::transfer_db1c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashSetPolicy_DictionaryEntry_string> {
    #[inline]
    pub unsafe fn construct_9018(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        FlatHashSetPolicy_DictionaryEntry_string::construct_5240(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_0822(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
        args: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        FlatHashSetPolicy_DictionaryEntry_string::construct_db71(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry<basic_string<i8>>,
    ) -> integral_constant<bool> {
        FlatHashSetPolicy_DictionaryEntry_string::destroy_allocator_DictionaryEntry_string(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        new_slot: *mut DictionaryEntry<basic_string<i8>>,
        old_slot: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        Self::transfer_impl_allocator_DictionaryEntry_string(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank0::<FlatHashSetPolicy_DictionaryEntry_string> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        new_slot: *mut DictionaryEntry<basic_string<i8>>,
        old_slot: *mut DictionaryEntry<basic_string<i8>>,
        p4: common_policy_traits_Rank0<FlatHashSetPolicy_DictionaryEntry_string>,
    ) {
        Self::construct_0822(alloc_, new_slot, Self::container_internal_element_T_85_c9d7d(old_slot));
        Self::destroy_allocator_DictionaryEntry_string(alloc_, old_slot);
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn construct_2720(
        alloc_: *mut allocator<DictionaryEntry<vector_JsType>>,
        slot: *mut DictionaryEntry<vector_JsType>,
        args: *const DictionaryEntry<vector_JsType>,
    ) {
        FlatHashSetPolicy::<DictionaryEntry<vector_JsType>>::construct_5cd9(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn construct_allocator_string_string_ref(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        FlatHashSetPolicy::<basic_string<i8>>::construct_allocator_string_string_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_string_string(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
        args: *mut basic_string<i8>,
    ) {
        FlatHashSetPolicy::<basic_string<i8>>::construct_allocator_string_string(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_string(
        alloc_: *mut allocator<basic_string<i8>>,
        slot: *mut basic_string<i8>,
    ) -> integral_constant<bool> {
        FlatHashSetPolicy::<basic_string<i8>>::destroy_allocator_string(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_allocator_string(
        alloc_: *mut allocator<basic_string<i8>>,
        new_slot: *mut basic_string<i8>,
        old_slot: *mut basic_string<i8>,
    ) {
        Self::transfer_impl_allocator_string(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashSetPolicy_string_Rank0 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator_string(
        alloc_: *mut allocator<basic_string<i8>>,
        new_slot: *mut basic_string<i8>,
        old_slot: *mut basic_string<i8>,
        p4: common_policy_traits_FlatHashSetPolicy_string_Rank0,
    ) {
        Self::construct_allocator_string_string(
            alloc_,
            new_slot,
            Self::container_internal_element_T_85_c9d7d(old_slot),
        );
        Self::destroy_allocator_string(alloc_, old_slot);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u8>> {
    #[inline]
    pub unsafe fn construct_allocator_u8_i8_ref(alloc_: *mut allocator<u8>, slot: *mut u8, args: i8) {
        FlatHashSetPolicy::<u8>::construct_allocator_u8_i8_ref(alloc_, slot, args);
    }
}

impl common_policy_traits<FlatHashSetPolicy<u32>> {
    #[inline]
    pub unsafe fn construct_allocator_u32_i32_ref(alloc_: *mut allocator<u32>, slot: *mut u32, args: i32) {
        FlatHashSetPolicy::<u32>::construct_allocator_u32_i32_ref(alloc_, slot, args);
    }
}

impl common_policy_traits_602a {
    #[inline]
    pub unsafe fn destroy_2aac(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, vector_ASTNode_ptr>::destroy_17b5(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_730b(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        old_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) {
        Self::transfer_impl_e7a7(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_602a_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_e7a7(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        old_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        p4: common_policy_traits_602a_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, vector_ASTNode_ptr>::transfer_9bd2(alloc_, new_slot, old_slot)
    }
}
