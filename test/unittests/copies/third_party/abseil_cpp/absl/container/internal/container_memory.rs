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

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_DictionaryEntry_string};
use crate::lib::__memory::allocator::{allocator, allocator_84fc, allocator_AlignedType_1};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__new::launder::launder;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair, pair_FastTypeIdType_fn, pair_const_string_f1fd, pair_const_string_pair_fn_fn};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_ASTNode_ptr, vector_JsType, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50, tuple_fn_ref_fn_ref};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::value_;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType, EqualElement, EqualElement_0d02, EqualElement_5e64, EqualElement_FastTypeIdType_9acc,
    EqualElement_SnapshotScopeId_b327, EqualElement_i32_equal_to_u32, EqualElement_i8_equal_to_u8,
    EqualElement_string_StringEq, EqualElement_string_view_StringEq, EqualElement_u16_equal_to_u16,
    EqualElement_u8_equal_to_u8, HashElement_583b, HashElement_586e, HashElement_9783,
    HashElement_Hash_DictionaryEntry_string_1_0, HashElement_Hash_FastTypeIdType_1_0,
    HashElement_Hash_SnapshotScopeId_1_0, HashElement_Hash_u16_1_0, HashElement_Hash_u32_1_0, HashElement_Hash_u8_1_0,
    HashElement_PrefilterHash_0_8, HashElement_StateHash_0_8, HashElement_StringHash_1_0, HashKey_20ff, HashKey_7208,
    HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0, HashKey_Hash_u16_u16_1_0,
    HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0, HashKey_PrefilterHash_Prefilter_ptr_0_8,
    HashKey_StateHash_State_ptr_0_8, HashKey_StringHash_string_1_0, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
    IsDestructionTrivial, PairConstFirst, container_internal_HashElement_Hash_1_0_46bd6,
    container_internal_HashElement_Hash_1_0_8d4a9, map_slot_policy, map_slot_policy_string_pair_fn_fn,
    map_slot_policy_string_unique_ptr_MoveOnlyAny, map_slot_type, map_slot_type_string_pair_fn_fn,
    map_slot_type_string_unique_ptr_MoveOnlyAny,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Hash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, raw_hash_set_2a54_iterator,
    raw_hash_set_3b56_EmplaceDecomposable, raw_hash_set_3b56_iterator, raw_hash_set_939e_EmplaceDecomposable,
    raw_hash_set_939e_iterator, raw_hash_set_9456_EmplaceDecomposable, raw_hash_set_9456_iterator,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_dc7d_iterator, raw_hash_set_ea0c_EmplaceDecomposable,
    raw_hash_set_ea0c_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed, Hash_DictionaryEntry_string};
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual, DFA_StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct AlignedType_2 {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

/// Allocates at least n bytes aligned to the specified alignment.
/// Alignment must be a power of 2. It must be positive.
///
/// Note that many allocators don't honor alignment requirements above certain
/// threshold (usually either alignof(std::max_align_t) or alignof(void*)).
/// Allocate() doesn't apply alignment corrections. If the underlying allocator
/// returns insufficiently alignment pointer, that's what you are going to get.
pub unsafe fn Allocate_1_allocator_i8(alloc_: *mut allocator<i8>, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_1::new::<i8>(*alloc_);
    let p = allocator_traits::<allocator_AlignedType_1>::__Cr_allocate_T_usize_80731(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    ) as *mut rt::c_void;
    p
}

/// The pointer must have been previously obtained by calling
/// Allocate<Alignment>(alloc, n).
pub unsafe fn Deallocate_1_allocator_i8(alloc_: *mut allocator<i8>, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_1::new::<i8>(*alloc_);
    allocator_traits::<allocator_AlignedType_1>::__Cr_deallocate_T_T_usize_3a201(
        &raw mut my_mem_alloc,
        p as *mut AlignedType<1, i8>,
        n.wrapping_add(size_of::<AlignedType<1, i8>>()).wrapping_sub(1),
    );
}

/// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_af1b(f: *mut EqualElement_FastTypeIdType_9acc, p: *mut pair_FastTypeIdType_fn) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_FastTypeIdType_9acc::call_FastTypeIdType_1318(
        f,
        *PairConstFirst::<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_1345(f: *mut EqualElement_string_StringEq, p: *mut pair_const_string_pair_fn_fn) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_string_StringEq::call_string_string_ref_pair_fn_fn_ref(
        f,
        PairConstFirst::<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_aeb7(
    f: *mut EqualElement_SnapshotScopeId_b327,
    p: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_SnapshotScopeId_b327::call_SnapshotScopeId_3eef(
        f,
        *PairConstFirst::<SnapshotScopeId, *mut SnapshotSourceScopeData>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_fff8(f: *mut HashElement_Hash_FastTypeIdType_1_0, p: *mut pair_FastTypeIdType_fn) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType_3815(
        f,
        *PairConstFirst::<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_72d6(
    f: *mut HashElement_Hash_SnapshotScopeId_1_0,
    p: *mut pair<SnapshotScopeId, *mut SnapshotSourceScopeData>,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId_4f64(
        f,
        *PairConstFirst::<SnapshotScopeId, *mut SnapshotSourceScopeData>(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_bafa(
    f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    k: *mut *mut DFA_State,
    v: *mut i32,
) -> pair<raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator, bool> {
    let key = k as *const *mut DFA_State;
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable::call_State_ptr_State_ptr_ref_i32(f, key, k, v)
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_f5f0(f: EqualElement_i8_equal_to_u8, arg: *mut u8) -> bool {
    let key = arg as *const u8;
    f.container_internal_call_u8_u8_ref_u8_ref_u8_ref_const_616_9e46e(*key, arg)
}

pub unsafe fn DecomposeValue_fc36(f: *mut EqualElement_5e64, arg: *mut DictionaryEntry<basic_string<i8>>) -> bool {
    let key = arg as *const DictionaryEntry<basic_string<i8>>;
    EqualElement_5e64::call_27c5(f, key, arg)
}

pub unsafe fn DecomposeValue_e555(f: *mut EqualElement_0d02, arg: *mut DictionaryEntry<vector_JsType>) -> bool {
    let key = arg as *const DictionaryEntry<vector_JsType>;
    EqualElement_0d02::call_ba04(f, key, arg)
}

pub unsafe fn DecomposeValue_f249(f: EqualElement_i32_equal_to_u32, arg: *mut u32) -> bool {
    let key = arg as *const u32;
    f.container_internal_call_u32_u32_ref_u32_ref_u32_ref_const_616_e778c(*key, arg)
}

pub unsafe fn DecomposeValue_99c1(f: EqualElement<*mut DFA_State, DFA_StateEqual>, arg: *mut *mut DFA_State) -> bool {
    let key = arg as *const *mut DFA_State;
    f.call_State_ptr_State_ptr_ref(*key, arg)
}

pub unsafe fn DecomposeValue_8e6c(
    f: EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual>,
    arg: *mut *mut Prefilter,
) -> bool {
    let key = arg as *const *mut Prefilter;
    f.call_Prefilter_ptr_Prefilter_ptr_ref(*key, arg)
}

pub unsafe fn DecomposeValue_d083(f: *mut EqualElement_string_StringEq, arg: *mut basic_string<i8>) -> bool {
    let key = arg as *const basic_string<i8>;
    EqualElement_string_StringEq::container_internal_call_string_string_ref_string_ref_string_ref_const_616_ab594(
        f, key, arg,
    )
}

pub unsafe fn DecomposeValue_ea22(f: EqualElement_string_view_StringEq, arg: *mut basic_string<i8>) -> bool {
    let key = arg as *const basic_string<i8>;
    f.container_internal_call_string_string_ref_string_ref_string_ref_const_616_0c116(key, arg)
}

pub unsafe fn DecomposeValue_bf72(f: *mut EqualElement_u8_equal_to_u8, arg: *mut u8) -> bool {
    let key = arg as *const u8;
    EqualElement_u8_equal_to_u8::container_internal_call_u8_u8_ref_u8_ref_u8_ref_const_616_c3b59(f, *key, arg)
}

pub unsafe fn DecomposeValue_2927(f: *mut EqualElement_u16_equal_to_u16, arg: *mut u16) -> bool {
    let key = arg as *const u16;
    EqualElement_u16_equal_to_u16::call_u16_u16_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_5da0(f: *mut HashElement_StringHash_1_0, arg: *mut basic_string<i8>) -> usize {
    let key = arg as *const basic_string<i8>;
    HashElement_StringHash_1_0::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_e4c6(
    f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
    arg: *mut DictionaryEntry<basic_string<i8>>,
) -> usize {
    let key = arg as *const DictionaryEntry<basic_string<i8>>;
    HashElement_Hash_DictionaryEntry_string_1_0::call_00b3(f, key, arg)
}

pub unsafe fn DecomposeValue_e88e(f: *mut HashElement_583b, arg: *mut DictionaryEntry<vector_JsType>) -> usize {
    let key = arg as *const DictionaryEntry<vector_JsType>;
    HashElement_583b::call_9552(f, key, arg)
}

pub unsafe fn DecomposeValue_HashElement_Hash_u8_1_0_u8_ref(f: *mut HashElement_Hash_u8_1_0, arg: *mut u8) -> usize {
    let key = arg as *const u8;
    HashElement_Hash_u8_1_0::call_u8_u8_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_HashElement_Hash_u16_1_0_u16_ref(
    f: *mut HashElement_Hash_u16_1_0,
    arg: *mut u16,
) -> usize {
    let key = arg as *const u16;
    HashElement_Hash_u16_1_0::call_u16_u16_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_56b7(f: *mut HashElement_StateHash_0_8, arg: *mut *mut DFA_State) -> usize {
    let key = arg as *const *mut DFA_State;
    HashElement_StateHash_0_8::call_State_ptr_State_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_c1e0(f: *mut HashElement_PrefilterHash_0_8, arg: *mut *mut Prefilter) -> usize {
    let key = arg as *const *mut Prefilter;
    HashElement_PrefilterHash_0_8::call_Prefilter_ptr_Prefilter_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_3c43(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy_DictionaryEntry_string>,
    arg: *const DictionaryEntry<basic_string<i8>>,
) -> pair<raw_hash_set_2a54_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy_DictionaryEntry_string>::call_8eac(
        f, key, arg,
    )
}

pub unsafe fn DecomposeValue_60a0(
    f: *mut raw_hash_set_9456_EmplaceDecomposable,
    arg: *const DictionaryEntry<vector_i32>,
) -> pair<raw_hash_set_9456_iterator, bool> {
    let key = arg;
    raw_hash_set_9456_EmplaceDecomposable::call_d2a3(f, key, arg)
}

pub unsafe fn DecomposeValue_162b(
    f: *mut raw_hash_set_939e_EmplaceDecomposable,
    arg: *const DictionaryEntry<vector_JsType>,
) -> pair<raw_hash_set_939e_iterator, bool> {
    let key = arg;
    raw_hash_set_939e_EmplaceDecomposable::call_442d(f, key, arg)
}

pub unsafe fn DecomposeValue_e6be(
    f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
    arg: *const DictionaryEntry<vector_u16>,
) -> pair<raw_hash_set_ea0c_iterator, bool> {
    let key = arg;
    raw_hash_set_ea0c_EmplaceDecomposable::call_e3df(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_State_ptr(
    f: *mut raw_hash_set_3b56_EmplaceDecomposable,
    arg: *mut *mut DFA_State,
) -> pair<raw_hash_set_3b56_iterator, bool> {
    let key = arg as *const *mut DFA_State;
    raw_hash_set_3b56_EmplaceDecomposable::call_State_ptr_State_ptr(f, key, arg)
}

pub unsafe fn DecomposeValue_fa1f(
    f: *mut raw_hash_set_dc7d_EmplaceDecomposable,
    arg: *mut *mut Prefilter,
) -> pair<raw_hash_set_dc7d_iterator, bool> {
    let key = arg as *const *mut Prefilter;
    raw_hash_set_dc7d_EmplaceDecomposable::call_Prefilter_ptr_Prefilter_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_string_ref(
    f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
    arg: *mut basic_string<i8>,
) -> pair<raw_hash_set_FlatHashSetPolicy_string_iterator, bool> {
    let key = arg as *const basic_string<i8>;
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_i8_ref(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
    arg: *const i8,
) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u8>>::call_i8_i8_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u8(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u8>>,
    arg: *mut u8,
) -> pair<raw_hash_set_FlatHashSetPolicy_u8_iterator, bool> {
    let key = arg as *const u8;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u8>>::call_u8_u8(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_i32_ref(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
    arg: *const i32,
) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
    let key = arg;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u32>>::call_i32_i32_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u32(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u32>>,
    arg: *mut u32,
) -> pair<raw_hash_set_FlatHashSetPolicy_u32_iterator, bool> {
    let key = arg as *const u32;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u32>>::call_u32_u32(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u16(
    f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<u16>>,
    arg: *mut u16,
) -> pair<raw_hash_set_FlatHashSetPolicy_u16_iterator, bool> {
    let key = arg as *const u16;
    container_internal_raw_hash_set_EmplaceDecomposable_fa565::<FlatHashSetPolicy<u16>>::call_u16_u16(f, key, arg)
}

impl map_slot_policy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn construct_c3f3(
        alloc_: *mut allocator<pair_const_string_pair_fn_fn>,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair_const_string_pair_fn_fn>>::construct_allocator_pair_const_string_pair_fn_fn_ref(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits::<allocator<pair_const_string_pair_fn_fn>>::construct_allocator_pair_const_string_pair_fn_fn_ref(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl map_slot_policy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn construct_298b(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_view_ref_c4d50,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        Self::emplace(slot);
        if value_ {
            allocator_traits::<allocator<pair_const_string_f1fd>>::construct_allocator_8405_ref(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
                *args_5,
            );
        } else {
            allocator_traits::<allocator<pair_const_string_f1fd>>::construct_allocator_8405_ref(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
                *args_5,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_6ee0(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator<pair_const_string_f1fd>>::destroy_allocator_8405_ref(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair_const_string_f1fd>>::destroy_allocator_8405_ref(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_68c9(
        alloc_: *mut allocator<pair_const_string_f1fd>,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair_const_string_f1fd>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_string_f1fd>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator<pair_const_string_f1fd>>::construct_04a2(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator<pair_const_string_f1fd>>::__Cr_construct_T_T_T_361_002fb::<MoveOnlyAny>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_6ee0(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy<i32, vector_ASTNode_ptr> {
    #[inline]
    pub unsafe fn destroy_9269(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) -> integral_constant<bool> {
        if value_ {
            allocator_traits::<allocator_84fc>::__Cr_destroy_T_T_372_d0237::<i32, *mut ASTNode>(
                *alloc_,
                (*slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator_84fc>::__Cr_destroy_T_T_372_d0237::<i32, *mut ASTNode>(
                *alloc_,
                &raw mut (*slot).value,
            );
        }
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn transfer_be9f(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
        old_slot: *mut map_slot_type<i32, vector_ASTNode_ptr>,
    ) -> integral_constant<bool> {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: integral_constant<bool> = rt::zeroed!(integral_constant<bool>);
        Self::emplace(new_slot);
        if is_relocatable.to_bool::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder::<*mut pair<i32, vector_ASTNode_ptr>>(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair<i32, vector_ASTNode_ptr>>(),
            );
            return is_relocatable;
        }
        if value_ {
            allocator_traits::<allocator_84fc>::__Cr_construct_T_T_T_361_19503::<i32, *mut ASTNode>(
                *alloc_,
                (*new_slot).mutable_value(),
                (*old_slot).mutable_value(),
            );
        } else {
            allocator_traits::<allocator_84fc>::__Cr_construct_T_T_T_361_19503::<i32, *mut ASTNode>(
                *alloc_,
                &raw mut (*new_slot).value,
                &raw mut (*old_slot).value,
            );
        }
        Self::destroy_9269(alloc_, old_slot);
        is_relocatable
    }
}

impl HashElement_StringHash_1_0 {
    #[inline]
    pub unsafe fn call_string_string_ref(
        this: *const Self,
        key: *const basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string(StringHash { _empty: 0 }, key, (*this).seed)
    }
}

impl HashElement_Hash_FastTypeIdType_1_0 {
    #[inline]
    pub unsafe fn call_FastTypeIdType_3815(
        this: *const Self,
        key: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_f283(
            Hash::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_FastTypeIdType(this: *const Self, key: FastTypeIdType) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_f283(
            Hash::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_DictionaryEntry_string_1_0 {
    #[inline]
    pub unsafe fn call_00b3(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_843b(
            Hash_DictionaryEntry_string { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_string(
        this: *const Self,
        key: *const DictionaryEntry<basic_string<i8>>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_843b(
            Hash_DictionaryEntry_string { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_583b {
    #[inline]
    pub unsafe fn call_9552(
        this: *const Self,
        key: *const DictionaryEntry<vector_JsType>,
        p2: *mut DictionaryEntry<vector_JsType>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_0362(
            Hash::<DictionaryEntry<vector_JsType>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_vector_u8(
        this: *const Self,
        key: *const DictionaryEntry<vector_JsType>,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_0362(
            Hash::<DictionaryEntry<vector_JsType>> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_u8_1_0 {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, key: i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_i8(
            Hash::<u8> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_u8_u8_ref(this: *const Self, key: u8, p2: *mut u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_u8(
            Hash::<u8> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_u8(this: *const Self, key: u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_u8(
            Hash::<u8> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_u32_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_i32_i32_ref_const_580_e4da8(this: *const Self, key: i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u32_i32(
            Hash::<u32> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_u16_1_0 {
    #[inline]
    pub unsafe fn call_u16_u16_ref(this: *const Self, key: u16, p2: *mut u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u16_u16(
            Hash::<u16> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_u16(this: *const Self, key: u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u16_u16(
            Hash::<u16> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_Hash_SnapshotScopeId_1_0 {
    #[inline]
    pub unsafe fn call_SnapshotScopeId_4f64(
        this: *const Self,
        key: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_2735(
            Hash::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }

    #[inline]
    pub unsafe fn call_SnapshotScopeId(this: *const Self, key: SnapshotScopeId) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_2735(
            Hash::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData },
            key,
            (*this).seed,
        )
    }
}

impl HashElement_StateHash_0_8 {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref(
        this: *const Self,
        key: *mut DFA_State,
        p2: *mut *mut DFA_State,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        DFA_StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        DFA_StateHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashElement_PrefilterHash_0_8 {
    #[inline]
    pub unsafe fn call_Prefilter_ptr_Prefilter_ptr_ref(
        this: *const Self,
        key: *mut Prefilter,
        p2: *mut *mut Prefilter,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterTree_PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_Prefilter_ptr(this: *const Self, key: *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        PrefilterTree_PrefilterHash { _empty: 0 }.call(key) ^ (*this).seed
    }
}

impl HashKey_StringHash_string_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_8c9c4(this: *const Self, seed: usize) -> usize {
        HashElement_StringHash_1_0::call_string(
            &HashElement_StringHash_1_0::container_internal_new_T_usize_0268f(StringHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    /// Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_9a8a7(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_8c9c4(data as *const Self, seed)
    }
}

impl HashKey_e643 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_26a09(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
            &HashElement_Hash_FastTypeIdType_1_0::container_internal_new_T_usize_0268f(
                Hash::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_23919(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_26a09(data as *const Self, seed)
    }
}

impl HashKey_864a {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_ecfed(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
            &HashElement_Hash_DictionaryEntry_string_1_0::container_internal_new_T_usize_0268f(
                Hash_DictionaryEntry_string { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_16c3d(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_ecfed(data as *const Self, seed)
    }
}

impl HashKey_d8e6 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_4c61a(this: *const Self, seed: usize) -> usize {
        HashElement_583b::call_DictionaryEntry_vector_u8(
            &HashElement_583b::container_internal_new_T_usize_0268f(
                Hash::<DictionaryEntry<vector_JsType>> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_901fb(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_4c61a(data as *const Self, seed)
    }
}

impl HashKey_Hash_u8_i8_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_27350(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u8_1_0::call_i8(
            &HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(
                Hash::<u8> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_978ff(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_27350(data as *const Self, seed)
    }
}

impl HashKey_Hash_u8_u8_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_c9dc3(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u8_1_0::call_u8(
            &HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(
                Hash::<u8> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_b260d(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_c9dc3(data as *const Self, seed)
    }
}

impl HashKey_Hash_u32_i32_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_77dcf(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u32_1_0::container_internal_call_i32_i32_ref_const_580_e4da8(
            &HashElement_Hash_u32_1_0::container_internal_new_T_usize_0268f(
                Hash::<u32> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_a7f72(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_77dcf(data as *const Self, seed)
    }
}

impl HashKey_Hash_u16_u16_1_0 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_5d486(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u16_1_0::call_u16(
            &HashElement_Hash_u16_1_0::container_internal_new_T_usize_0268f(
                Hash::<u16> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_9a69f(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_5d486(data as *const Self, seed)
    }
}

impl HashKey_ef0b {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_8836d(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
            &HashElement_Hash_SnapshotScopeId_1_0::container_internal_new_T_usize_0268f(
                Hash::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_5f8db(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_8836d(data as *const Self, seed)
    }
}

impl HashKey_StateHash_State_ptr_0_8 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_46056(this: *const Self, seed: usize) -> usize {
        HashElement_StateHash_0_8::call_State_ptr(
            &HashElement_StateHash_0_8::container_internal_new_T_usize_42673(DFA_StateHash { _empty: 0 }, seed),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_73547(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_46056(data as *const Self, seed)
    }
}

impl HashKey_PrefilterHash_Prefilter_ptr_0_8 {
    #[inline]
    pub unsafe fn container_internal_call_usize_const_530c5(this: *const Self, seed: usize) -> usize {
        HashElement_PrefilterHash_0_8::call_Prefilter_ptr(
            &HashElement_PrefilterHash_0_8::container_internal_new_T_usize_42673(
                PrefilterTree_PrefilterHash { _empty: 0 },
                seed,
            ),
            (*this).key,
        )
    }

    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_5106b(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_530c5(data as *const Self, seed)
    }
}

impl HashKey_Hash_State_ptr_1_0 {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_ca2b6(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl HashKey_Hash_Regexp_ptr_1_0 {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_6092a(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_0d767(data as *const Self, seed)
    }
}

impl HashKey_20ff {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_5aa25(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_67cb5(data as *const Self, seed)
    }
}

impl HashKey_7208 {
    #[inline]
    pub unsafe fn container_internal_GetHash_void_ptr_usize_94c4a(data: *mut rt::c_void, seed: usize) -> usize {
        Self::container_internal_call_usize_const_67cb5(data as *const Self, seed)
    }
}

impl EqualElement_FastTypeIdType_9acc {
    #[inline]
    pub unsafe fn call_FastTypeIdType_1318(
        this: *const Self,
        lhs: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> bool {
        __Cr_equal_to_7c429::<FastTypeIdType> { _empty: 0, _of: std::marker::PhantomData }
            .call_FastTypeIdType_ref(lhs, (*this).rhs)
    }
}

impl EqualElement_i8_equal_to_u8 {
    #[inline]
    pub unsafe fn container_internal_call_u8_u8_ref_u8_ref_u8_ref_const_616_9e46e(self, lhs: u8, p2: *mut u8) -> bool {
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(lhs, self.rhs as u8)
    }
}

impl EqualElement_5e64 {
    #[inline]
    pub unsafe fn call_27c5(
        this: *const Self,
        lhs: *const DictionaryEntry<basic_string<i8>>,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) -> bool {
        equal_to_DictionaryEntry_string { _empty: 0, _of: std::marker::PhantomData }
            .call_DictionaryEntry_string_ref(lhs, (*this).rhs)
    }
}

impl EqualElement_0d02 {
    #[inline]
    pub unsafe fn call_ba04(
        this: *const Self,
        lhs: *const DictionaryEntry<vector_JsType>,
        p2: *mut DictionaryEntry<vector_JsType>,
    ) -> bool {
        __Cr_equal_to_7c429::<DictionaryEntry<vector_JsType>> { _empty: 0, _of: std::marker::PhantomData }
            .call_DictionaryEntry_vector_u8_ref(lhs, (*this).rhs)
    }
}

impl EqualElement_i32_equal_to_u32 {
    #[inline]
    pub unsafe fn container_internal_call_u32_u32_ref_u32_ref_u32_ref_const_616_e778c(
        self,
        lhs: u32,
        p2: *mut u32,
    ) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(lhs, self.rhs as u32)
    }
}

impl EqualElement<*mut DFA_State, DFA_StateEqual> {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref(self, lhs: *mut DFA_State, p2: *mut *mut DFA_State) -> bool {
        DFA_StateEqual { _empty: 0 }.call(lhs, self.rhs)
    }
}

impl EqualElement<*mut Prefilter, PrefilterTree_PrefilterEqual> {
    #[inline]
    pub unsafe fn call_Prefilter_ptr_Prefilter_ptr_ref(self, lhs: *mut Prefilter, p2: *mut *mut Prefilter) -> bool {
        PrefilterTree_PrefilterEqual { _empty: 0 }.call(lhs, self.rhs)
    }
}

impl EqualElement_string_StringEq {
    #[inline]
    pub unsafe fn call_string_string_ref_pair_fn_fn_ref(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *const basic_string<i8>,
        p3: *mut pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    ) -> bool {
        StringEq { _empty: 0 }
            .call(<basic_string<i8>>::to_string_view(lhs), <basic_string<i8>>::to_string_view((*this).rhs))
    }

    #[inline]
    pub unsafe fn container_internal_call_string_string_ref_string_ref_string_ref_const_616_ab594(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool {
        StringEq { _empty: 0 }
            .call(<basic_string<i8>>::to_string_view(lhs), <basic_string<i8>>::to_string_view((*this).rhs))
    }
}

impl EqualElement_string_view_StringEq {
    #[inline]
    pub unsafe fn container_internal_call_string_string_ref_string_ref_string_ref_const_616_0c116(
        self,
        lhs: *const basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool {
        StringEq { _empty: 0 }.call(<basic_string<i8>>::to_string_view(lhs), self.rhs)
    }
}

impl EqualElement_u8_equal_to_u8 {
    #[inline]
    pub unsafe fn container_internal_call_u8_u8_ref_u8_ref_u8_ref_const_616_c3b59(
        this: *const Self,
        lhs: u8,
        p2: *mut u8,
    ) -> bool {
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(lhs, (*this).rhs)
    }
}

impl EqualElement_u16_equal_to_u16 {
    #[inline]
    pub unsafe fn call_u16_u16_ref(this: *const Self, lhs: u16, p2: *mut u16) -> bool {
        __Cr_equal_to_7c429::<u16> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_638f9(lhs, (*this).rhs)
    }
}

impl EqualElement_SnapshotScopeId_b327 {
    #[inline]
    pub unsafe fn call_SnapshotScopeId_3eef(
        this: *const Self,
        lhs: SnapshotScopeId,
        p2: *const SnapshotScopeId,
        p3: *mut *mut SnapshotSourceScopeData,
    ) -> bool {
        __Cr_equal_to_7c429::<SnapshotScopeId> { _empty: 0, _of: std::marker::PhantomData }
            .call_SnapshotScopeId_ref(lhs, (*this).rhs)
    }
}

/// Type erased function to apply `Fn` to data inside of the `slot`.
/// The data is expected to have type `T`.
pub unsafe fn TypeErasedApplyToSlotFn_Hash_State_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*mut DFA_State>;
    container_internal_HashElement_Hash_1_0_46bd6::container_internal_call_T_const_580_1f193::<DFA_State>(
        &container_internal_HashElement_Hash_1_0_46bd6::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const *mut DFA_State),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Hash<*mut Regexp>;
    container_internal_HashElement_Hash_1_0_8d4a9::container_internal_call_T_const_580_1f193::<Regexp>(
        &container_internal_HashElement_Hash_1_0_8d4a9::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const *mut Regexp),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_a497(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<FastTypeIdType>;
    HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
        &HashElement_Hash_FastTypeIdType_1_0::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const FastTypeIdType),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_f815(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_DictionaryEntry_string;
    HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
        &HashElement_Hash_DictionaryEntry_string_1_0::container_internal_new_T_usize_0268f(*f, seed),
        slot as *const DictionaryEntry<basic_string<i8>>,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_16c0(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<vector_i32>>;
    HashElement_9783::container_internal_call_T_const_580_84855(
        &HashElement_9783::container_internal_new_T_usize_0268f(*f, seed),
        slot as *const DictionaryEntry<vector_i32>,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_bbe5(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<vector_JsType>>;
    HashElement_583b::call_DictionaryEntry_vector_u8(
        &HashElement_583b::container_internal_new_T_usize_0268f(*f, seed),
        slot as *const DictionaryEntry<vector_JsType>,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_2213(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<DictionaryEntry<vector_u16>>;
    HashElement_586e::container_internal_call_T_const_580_84855(
        &HashElement_586e::container_internal_new_T_usize_0268f(*f, seed),
        slot as *const DictionaryEntry<vector_u16>,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_u8_u8_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u8>;
    HashElement_Hash_u8_1_0::call_u8(
        &HashElement_Hash_u8_1_0::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const u8),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_u16_u16_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash<u16>;
    HashElement_Hash_u16_1_0::call_u16(
        &HashElement_Hash_u16_1_0::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const u16),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_1419(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash<SnapshotScopeId>;
    HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
        &HashElement_Hash_SnapshotScopeId_1_0::container_internal_new_T_usize_0268f(*f, seed),
        *(slot as *const SnapshotScopeId),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_StateHash_State_ptr_0_8(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const DFA_StateHash;
    HashElement_StateHash_0_8::call_State_ptr(
        &HashElement_StateHash_0_8::container_internal_new_T_usize_42673(*f, seed),
        *(slot as *const *mut DFA_State),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_PrefilterHash_Prefilter_ptr_0_8(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const PrefilterTree_PrefilterHash;
    HashElement_PrefilterHash_0_8::call_Prefilter_ptr(
        &HashElement_PrefilterHash_0_8::container_internal_new_T_usize_42673(*f, seed),
        *(slot as *const *mut Prefilter),
    )
}
