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

use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_u16_52d2b, allocator_u32, allocator_u8};
use crate::src::copies::lib::__new::launder::launder_u32;
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_usize_i32};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, tuple_string_view_ref};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits_FlatHashSetPolicy_u32, common_policy_traits_FlatHashSetPolicy_u32_Rank1,
    common_policy_traits_FlatHashSetPolicy_u32_Rank2,
};
use crate::src::zone::zone_allocator::ZoneAllocator_u32;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_2d65, allocator_8405, allocator_84fc, allocator_DictionaryEntry_string,
    allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8,
    allocator_Prefilter_ptr, allocator_State_ptr, allocator_pair_const_FastTypeIdType_fn,
    allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32, allocator_pair_const_i32_i32,
    allocator_pair_const_string_pair_fn_fn, allocator_pair_const_usize_i32,
};
use crate::test_::unittests::copies::lib::__new::launder::{
    launder_Prefilter_ptr, launder_State_ptr, launder_u16, launder_u8,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_7fba, pair_const_FastTypeIdType_fn, pair_const_Regexp_ptr_i32, pair_const_State_ptr_i32,
    pair_const_i32_vector_ASTNode_ptr, pair_const_string_f1fd, pair_const_string_pair_fn_fn,
};
use crate::test_::unittests::copies::lib::tuple::tuple_fn_ref_fn_ref;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_FastTypeIdType_fn, FlatHashMapPolicy_Regexp_ptr_i32, FlatHashMapPolicy_SnapshotScopeId_1ee8,
    FlatHashMapPolicy_State_ptr_i32, FlatHashMapPolicy_i32_i32, FlatHashMapPolicy_i32_vector_ASTNode_ptr,
    FlatHashMapPolicy_string_pair_fn_fn, FlatHashMapPolicy_string_string,
    FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny, FlatHashMapPolicy_usize_i32,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_DictionaryEntry_string, FlatHashSetPolicy_DictionaryEntry_vector_i32,
    FlatHashSetPolicy_DictionaryEntry_vector_u16, FlatHashSetPolicy_DictionaryEntry_vector_u8,
    FlatHashSetPolicy_Prefilter_ptr, FlatHashSetPolicy_State_ptr, FlatHashSetPolicy_string, FlatHashSetPolicy_u16,
    FlatHashSetPolicy_u8,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_FastTypeIdType_fn, map_slot_type_Regexp_ptr_i32, map_slot_type_SnapshotScopeId_9cc0,
    map_slot_type_State_ptr_i32, map_slot_type_i32_i32, map_slot_type_i32_vector_ASTNode_ptr,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_string, map_slot_type_string_unique_ptr_MoveOnlyAny,
    map_slot_type_usize_i32,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy_u32;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::regexp::Regexp;

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_32d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_602a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_161d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_45f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2cc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d02b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9972 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9307 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_da82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u16 {
    pub _empty: u8,
}

impl common_policy_traits_32d7 {
    // PRECONDITION: `slot` is UNINITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_ca80(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        args: *const FastTypeIdType,
        args_4: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        FlatHashMapPolicy_FastTypeIdType_fn::construct_6f63(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn construct_3de8(
        alloc_: *mut allocator_pair_const_i32_i32,
        slot: *mut map_slot_type_i32_i32,
        args: *const i32,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_i32_i32::construct_b41c(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_602a {
    #[inline]
    pub unsafe fn construct_401b(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_i32_vector_ASTNode_ptr::construct_28bd(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn construct_5897(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *mut *mut DFA_State,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_State_ptr_i32::construct_3acf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0a29(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *const *mut DFA_State,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_State_ptr_i32::construct_a7ca(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn construct_5c2f(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        args: *mut *mut Regexp,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_Regexp_ptr_i32::construct_d175(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_161d {
    #[inline]
    pub unsafe fn construct_5272(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_ref_7c4f5,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        FlatHashMapPolicy_string_pair_fn_fn::construct_dd9b(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_45f0 {
    #[inline]
    pub unsafe fn construct_6a0a(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_string_view_ref,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::construct_8c13(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn construct_8d76(
        alloc_: *mut allocator_pair_const_usize_i32,
        slot: *mut map_slot_type_usize_i32,
        args: *const usize,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_usize_i32::construct_da41(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_2cc3 {
    #[inline]
    pub unsafe fn construct_cf77(
        alloc_: *mut allocator_2d65,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        args: *const SnapshotScopeId,
        args_4: *mut *mut SnapshotSourceScopeData,
    ) {
        FlatHashMapPolicy_SnapshotScopeId_1ee8::construct_9df1(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_d02b {
    #[inline]
    pub unsafe fn construct_9018(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
        args: *const DictionaryEntry_string,
    ) {
        FlatHashSetPolicy_DictionaryEntry_string::construct_5240(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_0822(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
        args: *mut DictionaryEntry_string,
    ) {
        FlatHashSetPolicy_DictionaryEntry_string::construct_db71(alloc_, slot, args);
    }
}

impl common_policy_traits_9972 {
    #[inline]
    pub unsafe fn construct_251f(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
        args: *const DictionaryEntry_vector_i32,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::construct_5465(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_863b(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
        args: *mut DictionaryEntry_vector_i32,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::construct_8adc(alloc_, slot, args);
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn construct_2720(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
        args: *const DictionaryEntry_vector_u8,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::construct_5cd9(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_03f8(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
        args: *mut DictionaryEntry_vector_u8,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::construct_1590(alloc_, slot, args);
    }
}

impl common_policy_traits_da82 {
    #[inline]
    pub unsafe fn construct_2859(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
        args: *const DictionaryEntry_vector_u16,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::construct_66f8(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_d4ba(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
        args: *mut DictionaryEntry_vector_u16,
    ) {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::construct_214c(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn construct_allocator_State_ptr_State_ptr(
        alloc_: *mut allocator_State_ptr,
        slot: *mut *mut DFA_State,
        args: *mut DFA_State,
    ) {
        FlatHashSetPolicy_State_ptr::construct_allocator_State_ptr_State_ptr(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn construct_814b(
        alloc_: *mut allocator_Prefilter_ptr,
        slot: *mut *mut Prefilter,
        args: *mut Prefilter,
    ) {
        FlatHashSetPolicy_Prefilter_ptr::construct_e5e7(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn construct_allocator_string_string_ref(
        alloc_: *mut allocator_string,
        slot: *mut string,
        args: *mut string,
    ) {
        FlatHashSetPolicy_string::construct_allocator_string_string_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_string_string(
        alloc_: *mut allocator_string,
        slot: *mut string,
        args: *mut string,
    ) {
        FlatHashSetPolicy_string::construct_allocator_string_string(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn construct_allocator_u8_i8_ref(alloc_: *mut allocator_u8, slot: *mut u8, args: i8) {
        FlatHashSetPolicy_u8::construct_allocator_u8_i8_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_u8_u8(alloc_: *mut allocator_u8, slot: *mut u8, args: u8) {
        FlatHashSetPolicy_u8::construct_allocator_u8_u8(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn construct_allocator_u32_i32_ref(alloc_: *mut allocator_u32, slot: *mut u32, args: i32) {
        FlatHashSetPolicy_u32::construct_allocator_u32_i32_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_u32_u32(alloc_: *mut allocator_u32, slot: *mut u32, args: u32) {
        FlatHashSetPolicy_u32::construct_allocator_u32_u32(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_ZoneAllocator_u32_u32_ref(alloc_: *mut ZoneAllocator_u32, slot: *mut u32, args: u32) {
        FlatHashSetPolicy_u32::construct_ZoneAllocator_u32_u32_ref(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn construct_allocator_u16_u16(alloc_: *mut __Cr_allocator_u16_52d2b, slot: *mut u16, args: u16) {
        FlatHashSetPolicy_u16::construct_allocator_u16_u16(alloc_, slot, args);
    }
}

impl common_policy_traits_602a {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is UNINITIALIZED
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_2aac(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> false_type {
        FlatHashMapPolicy_i32_vector_ASTNode_ptr::destroy_17b5(alloc_, slot)
    }
}

impl common_policy_traits_45f0 {
    #[inline]
    pub unsafe fn destroy_c579(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> false_type {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::destroy_b0fe(alloc_, slot)
    }
}

impl common_policy_traits_d02b {
    #[inline]
    pub unsafe fn destroy_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        slot: *mut DictionaryEntry_string,
    ) -> false_type {
        FlatHashSetPolicy_DictionaryEntry_string::destroy_allocator_DictionaryEntry_string(alloc_, slot)
    }
}

impl common_policy_traits_9972 {
    #[inline]
    pub unsafe fn destroy_85d9(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        slot: *mut DictionaryEntry_vector_i32,
    ) -> false_type {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::destroy_56cd(alloc_, slot)
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn destroy_524f(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        slot: *mut DictionaryEntry_vector_u8,
    ) -> false_type {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::destroy_2944(alloc_, slot)
    }
}

impl common_policy_traits_da82 {
    #[inline]
    pub unsafe fn destroy_3161(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        slot: *mut DictionaryEntry_vector_u16,
    ) -> false_type {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::destroy_821b(alloc_, slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn destroy_allocator_string(alloc_: *mut allocator_string, slot: *mut string) -> false_type {
        FlatHashSetPolicy_string::destroy_allocator_string(alloc_, slot)
    }
}

impl common_policy_traits_32d7 {
    // Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    // allocator inside `old_slot` to `new_slot` can be transferred.
    //
    // OPTIONAL: defaults to:
    //
    //     clone(new_slot, std::move(*old_slot));
    //     destroy(old_slot);
    //
    // PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    // POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    //                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_0b0d(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        new_slot: *mut map_slot_type_FastTypeIdType_fn,
        old_slot: *mut map_slot_type_FastTypeIdType_fn,
    ) {
        Self::transfer_impl_7f53(alloc_, new_slot, old_slot, common_policy_traits_32d7_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_i32(
        alloc_: *mut allocator_pair_const_i32_i32,
        new_slot: *mut map_slot_type_i32_i32,
        old_slot: *mut map_slot_type_i32_i32,
    ) {
        Self::transfer_impl_c2df(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_i32_i32_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_602a {
    #[inline]
    pub unsafe fn transfer_730b(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        old_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) {
        Self::transfer_impl_e7a7(alloc_, new_slot, old_slot, common_policy_traits_602a_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_a63e(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        new_slot: *mut map_slot_type_State_ptr_i32,
        old_slot: *mut map_slot_type_State_ptr_i32,
    ) {
        Self::transfer_impl_ec51(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_State_ptr_i32_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_5e64(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        new_slot: *mut map_slot_type_Regexp_ptr_i32,
        old_slot: *mut map_slot_type_Regexp_ptr_i32,
    ) {
        Self::transfer_impl_6d02(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_161d {
    #[inline]
    pub unsafe fn transfer_df72(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        new_slot: *mut map_slot_type_string_pair_fn_fn,
        old_slot: *mut map_slot_type_string_pair_fn_fn,
    ) {
        Self::transfer_impl_2b49(alloc_, new_slot, old_slot, common_policy_traits_161d_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_45f0 {
    #[inline]
    pub unsafe fn transfer_ba49(
        alloc_: *mut allocator_8405,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) {
        Self::transfer_impl_fc53(alloc_, new_slot, old_slot, common_policy_traits_45f0_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_usize_i32(
        alloc_: *mut allocator_pair_const_usize_i32,
        new_slot: *mut map_slot_type_usize_i32,
        old_slot: *mut map_slot_type_usize_i32,
    ) {
        Self::transfer_impl_9c9e(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_usize_i32_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_2cc3 {
    #[inline]
    pub unsafe fn transfer_fcca(
        alloc_: *mut allocator_2d65,
        new_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        old_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) {
        Self::transfer_impl_24f0(alloc_, new_slot, old_slot, common_policy_traits_2cc3_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_d02b {
    #[inline]
    pub unsafe fn transfer_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        new_slot: *mut DictionaryEntry_string,
        old_slot: *mut DictionaryEntry_string,
    ) {
        Self::transfer_impl_allocator_DictionaryEntry_string(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_d02b_Rank2 { _empty: 0 } as *mut common_policy_traits_d02b_Rank2
                as *mut common_policy_traits_d02b_Rank0),
        );
    }
}

impl common_policy_traits_9972 {
    #[inline]
    pub unsafe fn transfer_672d(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        new_slot: *mut DictionaryEntry_vector_i32,
        old_slot: *mut DictionaryEntry_vector_i32,
    ) {
        Self::transfer_impl_edf4(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_9972_Rank2 { _empty: 0 } as *mut common_policy_traits_9972_Rank2
                as *mut common_policy_traits_9972_Rank0),
        );
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn transfer_b3d2(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        new_slot: *mut DictionaryEntry_vector_u8,
        old_slot: *mut DictionaryEntry_vector_u8,
    ) {
        Self::transfer_impl_dc95(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_9307_Rank2 { _empty: 0 } as *mut common_policy_traits_9307_Rank2
                as *mut common_policy_traits_9307_Rank0),
        );
    }
}

impl common_policy_traits_da82 {
    #[inline]
    pub unsafe fn transfer_5b3e(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        new_slot: *mut DictionaryEntry_vector_u16,
        old_slot: *mut DictionaryEntry_vector_u16,
    ) {
        Self::transfer_impl_0c0c(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_da82_Rank2 { _empty: 0 } as *mut common_policy_traits_da82_Rank2
                as *mut common_policy_traits_da82_Rank0),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_State_ptr(
        alloc_: *mut allocator_State_ptr,
        new_slot: *mut *mut DFA_State,
        old_slot: *mut *mut DFA_State,
    ) {
        Self::transfer_impl_allocator_State_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_State_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_State_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_State_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_Prefilter_ptr(
        alloc_: *mut allocator_Prefilter_ptr,
        new_slot: *mut *mut Prefilter,
        old_slot: *mut *mut Prefilter,
    ) {
        Self::transfer_impl_allocator_Prefilter_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn transfer_allocator_string(
        alloc_: *mut allocator_string,
        new_slot: *mut string,
        old_slot: *mut string,
    ) {
        Self::transfer_impl_allocator_string(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_string_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_string_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_string_Rank0),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn transfer_allocator_u8(alloc_: *mut allocator_u8, new_slot: *mut u8, old_slot: *mut u8) {
        Self::transfer_impl_allocator_u8_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_u8_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_u8_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_u8_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer_allocator_u32(alloc_: *mut allocator_u32, new_slot: *mut u32, old_slot: *mut u32) {
        Self::transfer_impl_allocator_u32_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_u32_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_u32_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_u32_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn transfer_allocator_u16(
        alloc_: *mut __Cr_allocator_u16_52d2b,
        new_slot: *mut u16,
        old_slot: *mut u16,
    ) {
        Self::transfer_impl_allocator_u16_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_u16_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_u16_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_u16_Rank1),
        );
    }
}

impl common_policy_traits_32d7 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    // Note: we use remove_const_t so that the two overloads have different args
    // in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element_523a(slot: *mut map_slot_type_FastTypeIdType_fn) -> *mut pair_const_FastTypeIdType_fn {
        FlatHashMapPolicy_FastTypeIdType_fn::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_i32_i32(slot: *mut map_slot_type_i32_i32) -> *mut pair_const_i32_i32 {
        FlatHashMapPolicy_i32_i32::element(slot)
    }
}

impl common_policy_traits_602a {
    #[inline]
    pub unsafe fn element_53bd(
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> *mut pair_const_i32_vector_ASTNode_ptr {
        FlatHashMapPolicy_i32_vector_ASTNode_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_State_ptr_i32(
        slot: *mut map_slot_type_State_ptr_i32,
    ) -> *mut pair_const_State_ptr_i32 {
        FlatHashMapPolicy_State_ptr_i32::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_Regexp_ptr_i32(
        slot: *mut map_slot_type_Regexp_ptr_i32,
    ) -> *mut pair_const_Regexp_ptr_i32 {
        FlatHashMapPolicy_Regexp_ptr_i32::element(slot)
    }
}

impl common_policy_traits_161d {
    #[inline]
    pub unsafe fn element_7e4b(slot: *mut map_slot_type_string_pair_fn_fn) -> *mut pair_const_string_pair_fn_fn {
        FlatHashMapPolicy_string_pair_fn_fn::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_string_string {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_string_string(
        slot: *mut map_slot_type_string_string,
    ) -> *mut pair_const_string_string {
        FlatHashMapPolicy_string_string::element(slot)
    }
}

impl common_policy_traits_45f0 {
    #[inline]
    pub unsafe fn element_3715(slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny) -> *mut pair_const_string_f1fd {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_usize_i32(slot: *mut map_slot_type_usize_i32) -> *mut pair_const_usize_i32 {
        FlatHashMapPolicy_usize_i32::element(slot)
    }
}

impl common_policy_traits_2cc3 {
    #[inline]
    pub unsafe fn element_20dc(slot: *mut map_slot_type_SnapshotScopeId_9cc0) -> *mut pair_7fba {
        FlatHashMapPolicy_SnapshotScopeId_1ee8::element(slot)
    }
}

impl common_policy_traits_d02b {
    #[inline]
    pub unsafe fn element_e2a7(slot: *mut DictionaryEntry_string) -> *mut DictionaryEntry_string {
        FlatHashSetPolicy_DictionaryEntry_string::element(slot)
    }
}

impl common_policy_traits_9972 {
    #[inline]
    pub unsafe fn element_cdd4(slot: *mut DictionaryEntry_vector_i32) -> *mut DictionaryEntry_vector_i32 {
        FlatHashSetPolicy_DictionaryEntry_vector_i32::element(slot)
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn element_f92d(slot: *mut DictionaryEntry_vector_u8) -> *mut DictionaryEntry_vector_u8 {
        FlatHashSetPolicy_DictionaryEntry_vector_u8::element(slot)
    }
}

impl common_policy_traits_da82 {
    #[inline]
    pub unsafe fn element_bfb9(slot: *mut DictionaryEntry_vector_u16) -> *mut DictionaryEntry_vector_u16 {
        FlatHashSetPolicy_DictionaryEntry_vector_u16::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_State_ptr(slot: *mut *mut DFA_State) -> *mut *mut DFA_State {
        FlatHashSetPolicy_State_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_Prefilter_ptr(slot: *mut *mut Prefilter) -> *mut *mut Prefilter {
        FlatHashSetPolicy_Prefilter_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_string(slot: *mut string) -> *mut string {
        FlatHashSetPolicy_string::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_u8(slot: *mut u8) -> *mut u8 { FlatHashSetPolicy_u8::element(slot) }
}

impl common_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_u16(slot: *mut u16) -> *mut u16 { FlatHashSetPolicy_u16::element(slot) }
}

impl common_policy_traits_32d7 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_FlatHashMapPolicy_i32_i32 {
    // Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_pair_const_i32_i32() -> bool { true }
}

impl common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_d494() -> bool { true }
}

impl common_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_pair_const_usize_i32() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_State_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_State_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_Prefilter_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_u8() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_u32() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_u16() -> bool { true }
}

// Use go/ranked-overloads for dispatching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d02b_Rank0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9972_Rank0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9307_Rank0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_da82_Rank0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string_Rank0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_State_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u8_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u16_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_32d7_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_i32_i32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_602a_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_State_ptr_i32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_161d_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_45f0_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_usize_i32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2cc3_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d02b_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9972_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9307_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_da82_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_State_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u8_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u16_Rank2 {
    pub _empty: u8,
}

impl common_policy_traits_32d7 {
    // Use auto -> decltype as an enabler.
    // P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    // node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_7f53(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        new_slot: *mut map_slot_type_FastTypeIdType_fn,
        old_slot: *mut map_slot_type_FastTypeIdType_fn,
        p4: common_policy_traits_32d7_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_FastTypeIdType_fn::transfer_bca4(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_i32_i32 {
    #[inline]
    pub unsafe fn transfer_impl_c2df(
        alloc_: *mut allocator_pair_const_i32_i32,
        new_slot: *mut map_slot_type_i32_i32,
        old_slot: *mut map_slot_type_i32_i32,
        p4: common_policy_traits_FlatHashMapPolicy_i32_i32_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_i32_i32::transfer_allocator_pair_const_i32_i32(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_602a {
    #[inline]
    pub unsafe fn transfer_impl_e7a7(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        old_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        p4: common_policy_traits_602a_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_i32_vector_ASTNode_ptr::transfer_9bd2(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_impl_ec51(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        new_slot: *mut map_slot_type_State_ptr_i32,
        old_slot: *mut map_slot_type_State_ptr_i32,
        p4: common_policy_traits_FlatHashMapPolicy_State_ptr_i32_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_State_ptr_i32::transfer_c12a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_impl_6d02(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        new_slot: *mut map_slot_type_Regexp_ptr_i32,
        old_slot: *mut map_slot_type_Regexp_ptr_i32,
        p4: common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_Regexp_ptr_i32::transfer_9375(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_161d {
    #[inline]
    pub unsafe fn transfer_impl_2b49(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        new_slot: *mut map_slot_type_string_pair_fn_fn,
        old_slot: *mut map_slot_type_string_pair_fn_fn,
        p4: common_policy_traits_161d_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_string_pair_fn_fn::transfer_aa18(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_45f0 {
    #[inline]
    pub unsafe fn transfer_impl_fc53(
        alloc_: *mut allocator_8405,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        p4: common_policy_traits_45f0_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny::transfer_db1c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_usize_i32 {
    #[inline]
    pub unsafe fn transfer_impl_9c9e(
        alloc_: *mut allocator_pair_const_usize_i32,
        new_slot: *mut map_slot_type_usize_i32,
        old_slot: *mut map_slot_type_usize_i32,
        p4: common_policy_traits_FlatHashMapPolicy_usize_i32_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_usize_i32::transfer_allocator_pair_const_usize_i32(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_2cc3 {
    #[inline]
    pub unsafe fn transfer_impl_24f0(
        alloc_: *mut allocator_2d65,
        new_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        old_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        p4: common_policy_traits_2cc3_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_SnapshotScopeId_1ee8::transfer_860a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_State_ptr {
    // This overload returns true_type for the trait below.
    // The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_allocator_State_ptr_void(
        p1: *mut allocator_State_ptr,
        new_slot: *mut *mut DFA_State,
        old_slot: *mut *mut DFA_State,
        p4: common_policy_traits_FlatHashSetPolicy_State_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_State_ptr(Self::element_FlatHashSetPolicy_State_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_State_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_Prefilter_ptr {
    #[inline]
    pub unsafe fn transfer_impl_allocator_Prefilter_ptr_void(
        p1: *mut allocator_Prefilter_ptr,
        new_slot: *mut *mut Prefilter,
        old_slot: *mut *mut Prefilter,
        p4: common_policy_traits_FlatHashSetPolicy_Prefilter_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_Prefilter_ptr(Self::element_FlatHashSetPolicy_Prefilter_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_Prefilter_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_u8 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_u8_void(
        p1: *mut allocator_u8,
        new_slot: *mut u8,
        old_slot: *mut u8,
        p4: common_policy_traits_FlatHashSetPolicy_u8_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_u8(Self::element_FlatHashSetPolicy_u8(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_u8(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_u32_void(
        p1: *mut allocator_u32,
        new_slot: *mut u32,
        old_slot: *mut u32,
        p4: common_policy_traits_FlatHashSetPolicy_u32_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_u32(Self::element_FlatHashSetPolicy_u32(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_u32(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_u16 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_u16_void(
        p1: *mut __Cr_allocator_u16_52d2b,
        new_slot: *mut u16,
        old_slot: *mut u16,
        p4: common_policy_traits_FlatHashSetPolicy_u16_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_u16(Self::element_FlatHashSetPolicy_u16(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_u16(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_d02b {
    #[inline]
    pub unsafe fn transfer_impl_allocator_DictionaryEntry_string(
        alloc_: *mut allocator_DictionaryEntry_string,
        new_slot: *mut DictionaryEntry_string,
        old_slot: *mut DictionaryEntry_string,
        p4: common_policy_traits_d02b_Rank0,
    ) {
        Self::construct_0822(alloc_, new_slot, Self::element_e2a7(old_slot));
        Self::destroy_allocator_DictionaryEntry_string(alloc_, old_slot);
    }
}

impl common_policy_traits_9972 {
    #[inline]
    pub unsafe fn transfer_impl_edf4(
        alloc_: *mut allocator_DictionaryEntry_vector_i32,
        new_slot: *mut DictionaryEntry_vector_i32,
        old_slot: *mut DictionaryEntry_vector_i32,
        p4: common_policy_traits_9972_Rank0,
    ) {
        Self::construct_863b(alloc_, new_slot, Self::element_cdd4(old_slot));
        Self::destroy_85d9(alloc_, old_slot);
    }
}

impl common_policy_traits_9307 {
    #[inline]
    pub unsafe fn transfer_impl_dc95(
        alloc_: *mut allocator_DictionaryEntry_vector_u8,
        new_slot: *mut DictionaryEntry_vector_u8,
        old_slot: *mut DictionaryEntry_vector_u8,
        p4: common_policy_traits_9307_Rank0,
    ) {
        Self::construct_03f8(alloc_, new_slot, Self::element_f92d(old_slot));
        Self::destroy_524f(alloc_, old_slot);
    }
}

impl common_policy_traits_da82 {
    #[inline]
    pub unsafe fn transfer_impl_0c0c(
        alloc_: *mut allocator_DictionaryEntry_vector_u16,
        new_slot: *mut DictionaryEntry_vector_u16,
        old_slot: *mut DictionaryEntry_vector_u16,
        p4: common_policy_traits_da82_Rank0,
    ) {
        Self::construct_d4ba(alloc_, new_slot, Self::element_bfb9(old_slot));
        Self::destroy_3161(alloc_, old_slot);
    }
}

impl common_policy_traits_FlatHashSetPolicy_string {
    #[inline]
    pub unsafe fn transfer_impl_allocator_string(
        alloc_: *mut allocator_string,
        new_slot: *mut string,
        old_slot: *mut string,
        p4: common_policy_traits_FlatHashSetPolicy_string_Rank0,
    ) {
        Self::construct_allocator_string_string(alloc_, new_slot, Self::element_FlatHashSetPolicy_string(old_slot));
        Self::destroy_allocator_string(alloc_, old_slot);
    }
}
