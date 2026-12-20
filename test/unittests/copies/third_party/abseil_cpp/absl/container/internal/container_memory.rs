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

use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::pair::{pair_const_string_string, pair_i32_i32, pair_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__functional::operations::{equal_to_i32, equal_to_u32};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_usize_i32, pair_usize_i32};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, tuple_string_view_ref};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_i32_equal_to_i32, EqualElement_string_StringEq, EqualElement_string_view_StringEq,
    EqualElement_usize_equal_to_usize, HashElement_Hash_i32_1_0, HashElement_Hash_u32_1_0, HashElement_Hash_usize_1_0,
    HashElement_StringHash_1_0,
};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{Hash_u32, Hash_usize};
use crate::test_::unittests::copies::lib::__functional::operations::{
    equal_to_DictionaryEntry_string, equal_to_DictionaryEntry_vector_i32, equal_to_DictionaryEntry_vector_u16,
    equal_to_DictionaryEntry_vector_u8, equal_to_FastTypeIdType, equal_to_SnapshotScopeId, equal_to_u16, equal_to_u8,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_2d65, allocator_8405, allocator_84fc, allocator_AlignedType_1, allocator_AlignedType_2,
    allocator_pair_const_FastTypeIdType_fn, allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32,
    allocator_pair_const_i32_i32, allocator_pair_const_string_pair_fn_fn, allocator_pair_const_usize_i32,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_0ce9, allocator_traits_0eb8, allocator_traits_7214, allocator_traits_a09b,
    allocator_traits_allocator_AlignedType_1, allocator_traits_allocator_AlignedType_2,
    allocator_traits_allocator_pair_const_i32_i32, allocator_traits_allocator_pair_const_usize_i32,
    allocator_traits_b1ad, allocator_traits_cfce, allocator_traits_f717,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
use crate::test_::unittests::copies::lib::__new::launder::{
    launder_0e3b, launder_7dc1, launder_e5c2, launder_pair_const_FastTypeIdType_fn, launder_pair_const_Regexp_ptr_i32,
    launder_pair_const_State_ptr_i32, launder_pair_const_i32_i32, launder_pair_const_string_pair_fn_fn,
    launder_pair_const_usize_i32,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_065a6, __Cr_pair_iterator_bool_1aaec, __Cr_pair_iterator_bool_2fbb2,
    __Cr_pair_iterator_bool_37e7a, __Cr_pair_iterator_bool_3db24, __Cr_pair_iterator_bool_573c0,
    __Cr_pair_iterator_bool_6c0d3, __Cr_pair_iterator_bool_8a149, __Cr_pair_iterator_bool_9a77d,
    __Cr_pair_iterator_bool_e8c7d, __Cr_pair_iterator_bool_ea733, pair_7fba, pair_FastTypeIdType_fn,
    pair_Regexp_ptr_i32, pair_SnapshotScopeId_18ff, pair_State_ptr_i32, pair_const_FastTypeIdType_fn,
    pair_const_Regexp_ptr_i32, pair_const_State_ptr_i32, pair_const_i32_vector_ASTNode_ptr, pair_const_string_f1fd,
    pair_const_string_pair_fn_fn, pair_fn_fn, pair_i32_vector_ASTNode_ptr, pair_string_pair_fn_fn,
    pair_string_unique_ptr_MoveOnlyAny,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_ASTNode_ptr;
use crate::test_::unittests::copies::lib::tuple::tuple_fn_ref_fn_ref;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Regexp_ptr_Eq, HashEq_Regexp_ptr_Hash, HashEq_State_ptr_Eq, HashEq_State_ptr_Hash,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54_EmplaceDecomposable, raw_hash_set_3b56_EmplaceDecomposable,
    raw_hash_set_939e_EmplaceDecomposable, raw_hash_set_9456_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
    raw_hash_set_dc7d_EmplaceDecomposable, raw_hash_set_ea0c_EmplaceDecomposable,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash_DictionaryEntry_string, Hash_DictionaryEntry_vector_i32, Hash_DictionaryEntry_vector_u16,
    Hash_DictionaryEntry_vector_u8, Hash_FastTypeIdType, Hash_SnapshotScopeId, Hash_u16, Hash_u8,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashWithSeed, Hash_i32};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual, DFA_StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};
use crate::third_party::re2::src::re2::regexp::Regexp;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedType_1 {
    // When alignment is sufficient for the allocated memory to store pointers,
    // include a pointer member so that swisstable backing arrays end up in the
    // pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct AlignedType_2 {
    // When alignment is sufficient for the allocated memory to store pointers,
    // include a pointer member so that swisstable backing arrays end up in the
    // pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

// Allocates at least n bytes aligned to the specified alignment.
// Alignment must be a power of 2. It must be positive.
//
// Note that many allocators don't honor alignment requirements above certain
// threshold (usually either alignof(std::max_align_t) or alignof(void*)).
// Allocate() doesn't apply alignment corrections. If the underlying allocator
// returns insufficiently alignment pointer, that's what you are going to get.
pub unsafe fn Allocate_1_allocator_i8(alloc_: *mut allocator_i8, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_1::new_i8(*alloc_);
    let p = allocator_traits_allocator_AlignedType_1::allocate(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<AlignedType_1>()).wrapping_sub(1),
    ) as *mut rt::c_void;
    p
}

pub unsafe fn Allocate_2_allocator_i8(alloc_: *mut allocator_i8, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_2::new_i8(*alloc_);
    let p = allocator_traits_allocator_AlignedType_2::allocate(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<AlignedType_2>()).wrapping_sub(1) / size_of::<AlignedType_2>(),
    ) as *mut rt::c_void;
    p
}

// Returns true if the destruction of the value with given Allocator will be
// trivial.
#[inline]
pub unsafe fn IsDestructionTrivial_15f8() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_d80f() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_1553() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_94b2() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_8abc() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_9ff9() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_964c() -> false_type { rt::zeroed!(false_type) }

#[inline]
pub unsafe fn IsDestructionTrivial_allocator_string_string() -> false_type { rt::zeroed!(false_type) }

// The pointer must have been previously obtained by calling
// Allocate<Alignment>(alloc, n).
pub unsafe fn Deallocate_1_allocator_i8(alloc_: *mut allocator_i8, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_1::new_i8(*alloc_);
    allocator_traits_allocator_AlignedType_1::deallocate(
        &raw mut my_mem_alloc,
        p as *mut AlignedType_1,
        n.wrapping_add(size_of::<AlignedType_1>()).wrapping_sub(1),
    );
}

pub unsafe fn Deallocate_2_allocator_i8(alloc_: *mut allocator_i8, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_2::new_i8(*alloc_);
    allocator_traits_allocator_AlignedType_2::deallocate(
        &raw mut my_mem_alloc,
        p as *mut AlignedType_2,
        n.wrapping_add(size_of::<AlignedType_2>()).wrapping_sub(1) / size_of::<AlignedType_2>(),
    );
}

// Ensures the argument is a std::pair, and returns std::pair::first as const&.
// Necessary for proper handling of public subclasses of std::pair.
pub unsafe fn PairConstFirst_const_FastTypeIdType_fn(p: *const pair_const_FastTypeIdType_fn) -> *const FastTypeIdType {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_i32_i32(p: *const pair_const_i32_i32) -> *const i32 { &raw const (*p).first }

pub unsafe fn PairConstFirst_const_i32_vector_ASTNode_ptr(p: *const pair_const_i32_vector_ASTNode_ptr) -> *const i32 {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_string_pair_fn_fn(p: *const pair_const_string_pair_fn_fn) -> *const string {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_string_7823(p: *const pair_const_string_f1fd) -> *const string {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_usize_i32(p: *const pair_const_usize_i32) -> *const usize { &raw const (*p).first }

pub unsafe fn PairConstFirst_eb16(p: *const pair_7fba) -> *const SnapshotScopeId { &raw const (*p).first }

pub unsafe fn PairConstFirst_const_State_ptr_i32(p: *const pair_const_State_ptr_i32) -> *const *mut DFA_State {
    &raw const (*p).first
}

pub unsafe fn PairConstFirst_const_Regexp_ptr_i32(p: *const pair_const_Regexp_ptr_i32) -> *const *mut Regexp {
    &raw const (*p).first
}

// A helper function for implementing apply() in map policies.
pub unsafe fn DecomposePair_af1b(
    f: *mut EqualElement_FastTypeIdType_9acc,
    p: *mut pair_const_FastTypeIdType_fn,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_FastTypeIdType_9acc::call_FastTypeIdType_1318(
        f,
        *PairConstFirst_const_FastTypeIdType_fn(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_ec70(f: *mut EqualElement_i32_equal_to_i32, p: *mut pair_const_i32_i32) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_i32_equal_to_i32::call_i32_i32_ref_i32_ref(
        f,
        *PairConstFirst_const_i32_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_cc34(
    f: *mut EqualElement_i32_equal_to_i32,
    p: *mut pair_const_i32_vector_ASTNode_ptr,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_i32_equal_to_i32::call_i32_i32_ref_0d4a(
        f,
        *PairConstFirst_const_i32_vector_ASTNode_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_1669(f: *mut EqualElement_State_ptr_Eq, p: *mut pair_const_State_ptr_i32) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_State_ptr_Eq::call_State_ptr_State_ptr_ref_i32_ref(
        f,
        *PairConstFirst_const_State_ptr_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_08b3(f: *mut EqualElement_Regexp_ptr_Eq, p: *mut pair_const_Regexp_ptr_i32) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_Regexp_ptr_Eq::call_Regexp_ptr_0531(
        f,
        *PairConstFirst_const_Regexp_ptr_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_1345(f: *mut EqualElement_string_StringEq, p: *mut pair_const_string_pair_fn_fn) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_string_StringEq::call_string_string_ref_pair_fn_fn_ref(
        f,
        PairConstFirst_const_string_pair_fn_fn(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_39ba(
    f: *mut EqualElement_string_view_StringEq,
    p: *mut pair_const_string_pair_fn_fn,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_string_view_StringEq::call_string_string_ref_pair_fn_fn_ref(
        f,
        PairConstFirst_const_string_pair_fn_fn(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_e793(f: *mut EqualElement_string_view_StringEq, p: *mut pair_const_string_f1fd) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_string_view_StringEq::call_string_9db5(
        f,
        PairConstFirst_const_string_7823(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_f1c6(f: *mut EqualElement_usize_equal_to_usize, p: *mut pair_const_usize_i32) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_usize_equal_to_usize::call_usize_usize_ref_i32_ref(
        f,
        *PairConstFirst_const_usize_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_aeb7(f: *mut EqualElement_SnapshotScopeId_b327, p: *mut pair_7fba) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    EqualElement_SnapshotScopeId_b327::call_SnapshotScopeId_3eef(
        f,
        *PairConstFirst_eb16(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_9332(
    f: *mut container_internal_HashElement_Hash_1_0_46bd6,
    p: *mut pair_const_State_ptr_i32,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    container_internal_HashElement_Hash_1_0_46bd6::call_State_ptr_State_ptr_ref_i32_ref(
        f,
        *PairConstFirst_const_State_ptr_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_5448(
    f: *mut container_internal_HashElement_Hash_1_0_8d4a9,
    p: *mut pair_const_Regexp_ptr_i32,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    container_internal_HashElement_Hash_1_0_8d4a9::call_Regexp_ptr_eceb(
        f,
        *PairConstFirst_const_Regexp_ptr_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_773f(f: *mut HashElement_StringHash_1_0, p: *mut pair_const_string_pair_fn_fn) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_StringHash_1_0::call_string_string_ref_pair_fn_fn_ref(
        f,
        PairConstFirst_const_string_pair_fn_fn(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_1c37(f: *mut HashElement_StringHash_1_0, p: *mut pair_const_string_f1fd) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_StringHash_1_0::call_string_c2f6(
        f,
        PairConstFirst_const_string_7823(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_fff8(
    f: *mut HashElement_Hash_FastTypeIdType_1_0,
    p: *mut pair_const_FastTypeIdType_fn,
) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType_3815(
        f,
        *PairConstFirst_const_FastTypeIdType_fn(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_fb6a(f: *mut HashElement_Hash_i32_1_0, p: *mut pair_const_i32_i32) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_i32_1_0::call_i32_i32_ref_i32_ref(
        f,
        *PairConstFirst_const_i32_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_3c50(f: *mut HashElement_Hash_i32_1_0, p: *mut pair_const_i32_vector_ASTNode_ptr) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_i32_1_0::call_i32_i32_ref_fbc4(
        f,
        *PairConstFirst_const_i32_vector_ASTNode_ptr(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_071f(f: *mut HashElement_Hash_usize_1_0, p: *mut pair_const_usize_i32) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_usize_1_0::call_usize_usize_ref_i32_ref(
        f,
        *PairConstFirst_const_usize_i32(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_72d6(f: *mut HashElement_Hash_SnapshotScopeId_1_0, p: *mut pair_7fba) -> usize {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId_4f64(
        f,
        *PairConstFirst_eb16(p),
        &raw const (*p).first,
        &raw mut (*p).second,
    )
}

pub unsafe fn DecomposePair_bafa(
    f: *mut raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable,
    k: *mut *mut DFA_State,
    v: *mut i32,
) -> __Cr_pair_iterator_bool_e8c7d {
    let key: *const *mut DFA_State = k;
    raw_hash_set_FlatHashMapPolicy_State_ptr_i32_EmplaceDecomposable::call_State_ptr_State_ptr_ref_i32(f, key, k, v)
}

// A helper function for implementing apply() in set policies.
pub unsafe fn DecomposeValue_f5f0(f: EqualElement_i8_equal_to_u8, arg: *mut u8) -> bool {
    let key: *const u8 = arg;
    f.call_u8_u8_ref(*key, arg)
}

pub unsafe fn DecomposeValue_fc36(f: *mut EqualElement_5e64, arg: *mut DictionaryEntry_string) -> bool {
    let key: *const DictionaryEntry_string = arg;
    EqualElement_5e64::call_27c5(f, key, arg)
}

pub unsafe fn DecomposeValue_3fc5(f: *mut EqualElement_c743, arg: *mut DictionaryEntry_vector_i32) -> bool {
    let key: *const DictionaryEntry_vector_i32 = arg;
    EqualElement_c743::call_3314(f, key, arg)
}

pub unsafe fn DecomposeValue_e555(f: *mut EqualElement_0d02, arg: *mut DictionaryEntry_vector_u8) -> bool {
    let key: *const DictionaryEntry_vector_u8 = arg;
    EqualElement_0d02::call_ba04(f, key, arg)
}

pub unsafe fn DecomposeValue_b7dd(f: *mut EqualElement_106c, arg: *mut DictionaryEntry_vector_u16) -> bool {
    let key: *const DictionaryEntry_vector_u16 = arg;
    EqualElement_106c::call_8892(f, key, arg)
}

pub unsafe fn DecomposeValue_f249(f: EqualElement_i32_equal_to_u32, arg: *mut u32) -> bool {
    let key: *const u32 = arg;
    f.call_u32_u32_ref(*key, arg)
}

pub unsafe fn DecomposeValue_99c1(f: EqualElement_State_ptr_StateEqual, arg: *mut *mut DFA_State) -> bool {
    let key: *const *mut DFA_State = arg;
    f.call_State_ptr_State_ptr_ref(*key, arg)
}

pub unsafe fn DecomposeValue_8e6c(f: EqualElement_Prefilter_ptr_PrefilterEqual, arg: *mut *mut Prefilter) -> bool {
    let key: *const *mut Prefilter = arg;
    f.call_Prefilter_ptr_Prefilter_ptr_ref(*key, arg)
}

pub unsafe fn DecomposeValue_d083(f: *mut EqualElement_string_StringEq, arg: *mut string) -> bool {
    let key: *const string = arg;
    EqualElement_string_StringEq::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_ea22(f: *mut EqualElement_string_view_StringEq, arg: *mut string) -> bool {
    let key: *const string = arg;
    EqualElement_string_view_StringEq::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_bf72(f: *mut EqualElement_u8_equal_to_u8, arg: *mut u8) -> bool {
    let key: *const u8 = arg;
    EqualElement_u8_equal_to_u8::call_u8_u8_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_2927(f: *mut EqualElement_u16_equal_to_u16, arg: *mut u16) -> bool {
    let key: *const u16 = arg;
    EqualElement_u16_equal_to_u16::call_u16_u16_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_5da0(f: *mut HashElement_StringHash_1_0, arg: *mut string) -> usize {
    let key: *const string = arg;
    HashElement_StringHash_1_0::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_e4c6(
    f: *mut HashElement_Hash_DictionaryEntry_string_1_0,
    arg: *mut DictionaryEntry_string,
) -> usize {
    let key: *const DictionaryEntry_string = arg;
    HashElement_Hash_DictionaryEntry_string_1_0::call_00b3(f, key, arg)
}

pub unsafe fn DecomposeValue_d12d(f: *mut HashElement_9783, arg: *mut DictionaryEntry_vector_i32) -> usize {
    let key: *const DictionaryEntry_vector_i32 = arg;
    HashElement_9783::call_443b(f, key, arg)
}

pub unsafe fn DecomposeValue_e88e(f: *mut HashElement_583b, arg: *mut DictionaryEntry_vector_u8) -> usize {
    let key: *const DictionaryEntry_vector_u8 = arg;
    HashElement_583b::call_9552(f, key, arg)
}

pub unsafe fn DecomposeValue_8c7b(f: *mut HashElement_586e, arg: *mut DictionaryEntry_vector_u16) -> usize {
    let key: *const DictionaryEntry_vector_u16 = arg;
    HashElement_586e::call_8f6e(f, key, arg)
}

pub unsafe fn DecomposeValue_HashElement_Hash_u8_1_0_u8_ref(f: *mut HashElement_Hash_u8_1_0, arg: *mut u8) -> usize {
    let key: *const u8 = arg;
    HashElement_Hash_u8_1_0::call_u8_u8_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_HashElement_Hash_u16_1_0_u16_ref(
    f: *mut HashElement_Hash_u16_1_0,
    arg: *mut u16,
) -> usize {
    let key: *const u16 = arg;
    HashElement_Hash_u16_1_0::call_u16_u16_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_56b7(f: *mut HashElement_StateHash_0_8, arg: *mut *mut DFA_State) -> usize {
    let key: *const *mut DFA_State = arg;
    HashElement_StateHash_0_8::call_State_ptr_State_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_c1e0(f: *mut HashElement_PrefilterHash_0_8, arg: *mut *mut Prefilter) -> usize {
    let key: *const *mut Prefilter = arg;
    HashElement_PrefilterHash_0_8::call_Prefilter_ptr_Prefilter_ptr_ref(f, *key, arg)
}

pub unsafe fn DecomposeValue_3c43(
    f: *mut raw_hash_set_2a54_EmplaceDecomposable,
    arg: *const DictionaryEntry_string,
) -> __Cr_pair_iterator_bool_ea733 {
    let key: *const DictionaryEntry_string = arg;
    raw_hash_set_2a54_EmplaceDecomposable::call_8eac(f, key, arg)
}

pub unsafe fn DecomposeValue_60a0(
    f: *mut raw_hash_set_9456_EmplaceDecomposable,
    arg: *const DictionaryEntry_vector_i32,
) -> __Cr_pair_iterator_bool_8a149 {
    let key: *const DictionaryEntry_vector_i32 = arg;
    raw_hash_set_9456_EmplaceDecomposable::call_d2a3(f, key, arg)
}

pub unsafe fn DecomposeValue_162b(
    f: *mut raw_hash_set_939e_EmplaceDecomposable,
    arg: *const DictionaryEntry_vector_u8,
) -> __Cr_pair_iterator_bool_37e7a {
    let key: *const DictionaryEntry_vector_u8 = arg;
    raw_hash_set_939e_EmplaceDecomposable::call_442d(f, key, arg)
}

pub unsafe fn DecomposeValue_e6be(
    f: *mut raw_hash_set_ea0c_EmplaceDecomposable,
    arg: *const DictionaryEntry_vector_u16,
) -> __Cr_pair_iterator_bool_2fbb2 {
    let key: *const DictionaryEntry_vector_u16 = arg;
    raw_hash_set_ea0c_EmplaceDecomposable::call_e3df(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_State_ptr(
    f: *mut raw_hash_set_3b56_EmplaceDecomposable,
    arg: *mut *mut DFA_State,
) -> __Cr_pair_iterator_bool_3db24 {
    let key: *const *mut DFA_State = arg;
    raw_hash_set_3b56_EmplaceDecomposable::call_State_ptr_State_ptr(f, key, arg)
}

pub unsafe fn DecomposeValue_fa1f(
    f: *mut raw_hash_set_dc7d_EmplaceDecomposable,
    arg: *mut *mut Prefilter,
) -> __Cr_pair_iterator_bool_1aaec {
    let key: *const *mut Prefilter = arg;
    raw_hash_set_dc7d_EmplaceDecomposable::call_Prefilter_ptr_Prefilter_ptr_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_string_ref(
    f: *mut raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable,
    arg: *mut string,
) -> __Cr_pair_iterator_bool_9a77d {
    let key: *const string = arg;
    raw_hash_set_FlatHashSetPolicy_string_EmplaceDecomposable::call_string_string_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_i8_ref(
    f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
    arg: *const i8,
) -> __Cr_pair_iterator_bool_6c0d3 {
    let key: *const i8 = arg;
    raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable::call_i8_i8_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u8(
    f: *mut raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable,
    arg: *mut u8,
) -> __Cr_pair_iterator_bool_6c0d3 {
    let key: *const u8 = arg;
    raw_hash_set_FlatHashSetPolicy_u8_EmplaceDecomposable::call_u8_u8(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_i32_ref(
    f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
    arg: *const i32,
) -> __Cr_pair_iterator_bool_065a6 {
    let key: *const i32 = arg;
    raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable::call_i32_i32_ref(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u32(
    f: *mut raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable,
    arg: *mut u32,
) -> __Cr_pair_iterator_bool_065a6 {
    let key: *const u32 = arg;
    raw_hash_set_FlatHashSetPolicy_u32_EmplaceDecomposable::call_u32_u32(f, key, arg)
}

pub unsafe fn DecomposeValue_EmplaceDecomposable_u16(
    f: *mut raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable,
    arg: *mut u16,
) -> __Cr_pair_iterator_bool_573c0 {
    let key: *const u16 = arg;
    raw_hash_set_FlatHashSetPolicy_u16_EmplaceDecomposable::call_u16_u16(f, key, arg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_FastTypeIdType_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_i32_vector_ASTNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_string_pair_fn_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_string_unique_ptr_MoveOnlyAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLayoutCompatible_SnapshotScopeId_2f2e {
    pub _empty: u8,
}

impl IsLayoutCompatible_FastTypeIdType_fn {
    // Whether pair<const K, V> and pair<K, V> are layout-compatible. If they are,
    // then it is safe to store them in a union and read from either.
    pub const value: bool = true;
}

impl IsLayoutCompatible_i32_i32 {
    pub const value: bool = true;
}

impl IsLayoutCompatible_i32_vector_ASTNode_ptr {
    pub const value: bool = true;
}

impl IsLayoutCompatible_State_ptr_i32 {
    pub const value: bool = true;
}

impl IsLayoutCompatible_Regexp_ptr_i32 {
    pub const value: bool = true;
}

impl IsLayoutCompatible_string_pair_fn_fn {
    pub const value: bool = true;
}

impl IsLayoutCompatible_string_unique_ptr_MoveOnlyAny {
    pub const value: bool = true;
}

impl IsLayoutCompatible_usize_i32 {
    pub const value: bool = true;
}

impl IsLayoutCompatible_SnapshotScopeId_2f2e {
    pub const value: bool = true;
}

// The internal storage type for key-value containers like flat_hash_map.
//
// It is convenient for the value_type of a flat_hash_map<K, V> to be
// pair<const K, V>; the "const K" prevents accidental modification of the key
// when dealing with the reference returned from find() and similar methods.
// However, this creates other problems; we want to be able to emplace(K, V)
// efficiently with move operations, and similarly be able to move a
// pair<K, V> in insert().
//
// The solution is this union, which aliases the const and non-const versions
// of the pair. This also allows flat_hash_map<const K, V> to work, even though
// that has the same efficiency issues with move in emplace() and insert() -
// but people do it anyway.
//
// If kMutableKeys is false, only the value member can be accessed.
//
// If kMutableKeys is true, key can be accessed through all slots while value
// and mutable_value must be accessed only via INITIALIZED slots. Slots are
// created and destroyed via mutable_value so that the key can be moved later.
//
// Accessing one of the union fields while the other is active is safe as
// long as they are layout-compatible, which is guaranteed by the definition of
// kMutableKeys. For C++11, the relevant section of the standard is
// https://timsong-cpp.github.io/cppwp/n3337/class.mem#19 (9.2.19)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_FastTypeIdType_fn {
    pub value: pair_const_FastTypeIdType_fn,
}

impl map_slot_type_FastTypeIdType_fn {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_FastTypeIdType_fn {
        &raw const *self as *mut pair_FastTypeIdType_fn
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut FastTypeIdType { &raw const *self as *mut FastTypeIdType }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_i32_i32 {
    pub value: pair_const_i32_i32,
}

impl map_slot_type_i32_i32 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_i32_i32 { &raw const *self as *mut pair_i32_i32 }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut i32 { &raw const *self as *mut i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_i32_vector_ASTNode_ptr {
    pub value: pair_const_i32_vector_ASTNode_ptr,
}

impl map_slot_type_i32_vector_ASTNode_ptr {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_i32_vector_ASTNode_ptr {
        &raw const *self as *mut pair_i32_vector_ASTNode_ptr
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut i32 { &raw const *self as *mut i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_State_ptr_i32 {
    pub value: pair_const_State_ptr_i32,
}

impl map_slot_type_State_ptr_i32 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_State_ptr_i32 { &raw const *self as *mut pair_State_ptr_i32 }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut *mut DFA_State { &raw const *self as *mut *mut DFA_State }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_Regexp_ptr_i32 {
    pub value: pair_const_Regexp_ptr_i32,
}

impl map_slot_type_Regexp_ptr_i32 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_Regexp_ptr_i32 { &raw const *self as *mut pair_Regexp_ptr_i32 }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut *mut Regexp { &raw const *self as *mut *mut Regexp }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_string_pair_fn_fn {
    pub value: pair_const_string_pair_fn_fn,
}

impl map_slot_type_string_pair_fn_fn {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_string_pair_fn_fn {
        &raw const *self as *mut pair_string_pair_fn_fn
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut string { &raw const *self as *mut string }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_string_string {
    pub value: pair_const_string_string,
}

impl map_slot_type_string_string {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_string_string { &raw const *self as *mut pair_string_string }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut string { &raw const *self as *mut string }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_string_unique_ptr_MoveOnlyAny {
    pub value: pair_const_string_f1fd,
}

impl map_slot_type_string_unique_ptr_MoveOnlyAny {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_string_unique_ptr_MoveOnlyAny {
        &raw const *self as *mut pair_string_unique_ptr_MoveOnlyAny
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut string { &raw const *self as *mut string }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_usize_i32 {
    pub value: pair_const_usize_i32,
}

impl map_slot_type_usize_i32 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_usize_i32 { &raw const *self as *mut pair_usize_i32 }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_type_SnapshotScopeId_9cc0 {
    pub value: pair_7fba,
}

impl map_slot_type_SnapshotScopeId_9cc0 {
    #[inline(always)]
    pub unsafe fn mutable_value(&self) -> *mut pair_SnapshotScopeId_18ff {
        &raw const *self as *mut pair_SnapshotScopeId_18ff
    }

    #[inline(always)]
    pub unsafe fn key(&self) -> *mut SnapshotScopeId { &raw const *self as *mut SnapshotScopeId }
}

impl map_slot_type_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_FastTypeIdType_fn) } }
}

impl map_slot_type_i32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_i32_i32) } }
}

impl map_slot_type_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_i32_vector_ASTNode_ptr) } }
}

impl map_slot_type_State_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_State_ptr_i32) } }
}

impl map_slot_type_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_Regexp_ptr_i32) } }
}

impl map_slot_type_string_pair_fn_fn {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_string_pair_fn_fn) } }
}

impl map_slot_type_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_string_f1fd) } }
}

impl map_slot_type_usize_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_const_usize_i32) } }
}

impl map_slot_type_SnapshotScopeId_9cc0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(pair_7fba) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_FastTypeIdType_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_i32_vector_ASTNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_State_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_Regexp_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_string_pair_fn_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_string_unique_ptr_MoveOnlyAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_slot_policy_SnapshotScopeId_3021 {
    pub _empty: u8,
}

impl map_slot_policy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_FastTypeIdType_fn) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_FastTypeIdType_fn::new());
    }
}

impl map_slot_policy_i32_i32 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_i32_i32) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_i32_i32::new());
    }
}

impl map_slot_policy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_i32_vector_ASTNode_ptr) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_i32_vector_ASTNode_ptr::new());
    }
}

impl map_slot_policy_State_ptr_i32 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_State_ptr_i32) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_State_ptr_i32::new());
    }
}

impl map_slot_policy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_Regexp_ptr_i32) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_Regexp_ptr_i32::new());
    }
}

impl map_slot_policy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_string_pair_fn_fn) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_string_pair_fn_fn::new());
    }
}

impl map_slot_policy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_string_unique_ptr_MoveOnlyAny::new());
    }
}

impl map_slot_policy_usize_i32 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_usize_i32) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_usize_i32::new());
    }
}

impl map_slot_policy_SnapshotScopeId_3021 {
    #[inline]
    pub unsafe fn emplace(slot: *mut map_slot_type_SnapshotScopeId_9cc0) {
        // The construction of union doesn't do anything at runtime but it allows us
        // to access its members without violating aliasing rules.
        rt::new_at(slot, map_slot_type_SnapshotScopeId_9cc0::new());
    }
}

impl map_slot_policy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn construct_5911(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        slot: *mut map_slot_type_FastTypeIdType_fn,
        args: *const FastTypeIdType,
        args_4: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_FastTypeIdType_fn::value {
            allocator_traits_b1ad::construct_3329(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_b1ad::construct_63e8(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_i32_i32 {
    #[inline]
    pub unsafe fn construct_9de7(
        alloc_: *mut allocator_pair_const_i32_i32,
        slot: *mut map_slot_type_i32_i32,
        args: *const i32,
        args_4: *mut i32,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_i32_i32::value {
            allocator_traits_allocator_pair_const_i32_i32::construct_pair_i32_i32_i32_ref_i32_0(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits_allocator_pair_const_i32_i32::construct_pair_const_i32_i32_i32_ref_i32_0(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }
}

impl map_slot_policy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn construct_a1ff(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_i32_vector_ASTNode_ptr::value {
            allocator_traits_a09b::construct_ebd7(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits_a09b::construct_e195(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl map_slot_policy_State_ptr_i32 {
    #[inline]
    pub unsafe fn construct_a0ee(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *mut *mut DFA_State,
        args_4: *mut i32,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_State_ptr_i32::value {
            allocator_traits_0eb8::construct_abe3(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_0eb8::construct_9c3e(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }

    #[inline]
    pub unsafe fn construct_d282(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        slot: *mut map_slot_type_State_ptr_i32,
        args: *const *mut DFA_State,
        args_4: *mut i32,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_State_ptr_i32::value {
            allocator_traits_0eb8::construct_cbb0(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_0eb8::construct_fb93(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn construct_193a(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        slot: *mut map_slot_type_Regexp_ptr_i32,
        args: *mut *mut Regexp,
        args_4: *mut i32,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_Regexp_ptr_i32::value {
            allocator_traits_f717::construct_5454(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_f717::construct_b707(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn construct_c3f3(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        slot: *mut map_slot_type_string_pair_fn_fn,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_string_ref_7c4f5,
        args_5: *mut tuple_fn_ref_fn_ref,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_string_pair_fn_fn::value {
            allocator_traits_7214::construct_b3be(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits_7214::construct_deea(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl map_slot_policy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn construct_298b(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_string_view_ref,
        args_5: *mut tuple,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_string_unique_ptr_MoveOnlyAny::value {
            allocator_traits_cfce::construct_546f(*alloc_, (*slot).mutable_value(), *args, *args_4, *args_5);
        } else {
            allocator_traits_cfce::construct_d91b(*alloc_, &raw mut (*slot).value, *args, *args_4, *args_5);
        }
    }
}

impl map_slot_policy_usize_i32 {
    #[inline]
    pub unsafe fn construct_cc98(
        alloc_: *mut allocator_pair_const_usize_i32,
        slot: *mut map_slot_type_usize_i32,
        args: *const usize,
        args_4: *mut i32,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_usize_i32::value {
            allocator_traits_allocator_pair_const_usize_i32::construct_pair_usize_i32_usize_ref_i32_0(
                *alloc_,
                (*slot).mutable_value(),
                *args,
                *args_4,
            );
        } else {
            allocator_traits_allocator_pair_const_usize_i32::construct_5f96(
                *alloc_,
                &raw mut (*slot).value,
                *args,
                *args_4,
            );
        }
    }
}

impl map_slot_policy_SnapshotScopeId_3021 {
    #[inline]
    pub unsafe fn construct_75de(
        alloc_: *mut allocator_2d65,
        slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        args: *const SnapshotScopeId,
        args_4: *mut *mut SnapshotSourceScopeData,
    ) {
        Self::emplace(slot);
        if IsLayoutCompatible_SnapshotScopeId_2f2e::value {
            allocator_traits_0ce9::construct_e2ee(*alloc_, (*slot).mutable_value(), *args, *args_4);
        } else {
            allocator_traits_0ce9::construct_59d3(*alloc_, &raw mut (*slot).value, *args, *args_4);
        }
    }
}

impl map_slot_policy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn destroy_9269(
        alloc_: *mut allocator_84fc,
        slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> false_type {
        if IsLayoutCompatible_i32_vector_ASTNode_ptr::value {
            allocator_traits_a09b::destroy_pair_i32_vector_ASTNode_ptr_0(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits_a09b::destroy_8c5d(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial_8abc()
    }
}

impl map_slot_policy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn destroy_32f8(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> false_type {
        if IsLayoutCompatible_string_pair_fn_fn::value {
            allocator_traits_7214::destroy_pair_string_pair_fn_fn_0(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits_7214::destroy_pair_const_string_pair_fn_fn_0(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial_9ff9()
    }
}

impl map_slot_policy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn destroy_6ee0(
        alloc_: *mut allocator_8405,
        slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> false_type {
        if IsLayoutCompatible_string_unique_ptr_MoveOnlyAny::value {
            allocator_traits_cfce::destroy_86ef(*alloc_, (*slot).mutable_value());
        } else {
            allocator_traits_cfce::destroy_7765(*alloc_, &raw mut (*slot).value);
        }
        IsDestructionTrivial_964c()
    }
}

impl map_slot_policy_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn transfer_b7c3(
        alloc_: *mut allocator_pair_const_FastTypeIdType_fn,
        new_slot: *mut map_slot_type_FastTypeIdType_fn,
        old_slot: *mut map_slot_type_FastTypeIdType_fn,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_FastTypeIdType_fn(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_FastTypeIdType_fn>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_FastTypeIdType_fn::value {
            allocator_traits_b1ad::construct_e4ba(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits_b1ad::construct_df5c(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy_i32_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_i32(
        alloc_: *mut allocator_pair_const_i32_i32,
        new_slot: *mut map_slot_type_i32_i32,
        old_slot: *mut map_slot_type_i32_i32,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_i32_i32(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_i32_i32>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_i32_i32::value {
            allocator_traits_allocator_pair_const_i32_i32::construct_pair_i32_i32_pair_i32_i32_0(
                *alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits_allocator_pair_const_i32_i32::construct_0f88(
                *alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl map_slot_policy_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn transfer_be9f(
        alloc_: *mut allocator_84fc,
        new_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
        old_slot: *mut map_slot_type_i32_vector_ASTNode_ptr,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_97821() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_7dc1(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_i32_vector_ASTNode_ptr>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_i32_vector_ASTNode_ptr::value {
            allocator_traits_a09b::construct_1f24(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits_a09b::construct_894a(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_9269(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy_State_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_a7ad(
        alloc_: *mut allocator_pair_const_State_ptr_i32,
        new_slot: *mut map_slot_type_State_ptr_i32,
        old_slot: *mut map_slot_type_State_ptr_i32,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_State_ptr_i32(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_State_ptr_i32>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_State_ptr_i32::value {
            allocator_traits_0eb8::construct_0e5f(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits_0eb8::construct_87d2(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_e9ac(
        alloc_: *mut allocator_pair_const_Regexp_ptr_i32,
        new_slot: *mut map_slot_type_Regexp_ptr_i32,
        old_slot: *mut map_slot_type_Regexp_ptr_i32,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_Regexp_ptr_i32(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_Regexp_ptr_i32>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_Regexp_ptr_i32::value {
            allocator_traits_f717::construct_9ce7(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits_f717::construct_b1b0(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

impl map_slot_policy_string_pair_fn_fn {
    #[inline]
    pub unsafe fn transfer_5b34(
        alloc_: *mut allocator_pair_const_string_pair_fn_fn,
        new_slot: *mut map_slot_type_string_pair_fn_fn,
        old_slot: *mut map_slot_type_string_pair_fn_fn,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_97821() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_string_pair_fn_fn(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_string_pair_fn_fn>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_string_pair_fn_fn::value {
            allocator_traits_7214::construct_3da6(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits_7214::construct_9c20(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_32f8(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn transfer_68c9(
        alloc_: *mut allocator_8405,
        new_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
        old_slot: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_97821() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_0e3b(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_string_f1fd>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_string_unique_ptr_MoveOnlyAny::value {
            allocator_traits_cfce::construct_04a2(*alloc_, (*new_slot).mutable_value(), (*old_slot).mutable_value());
        } else {
            allocator_traits_cfce::construct_e933(*alloc_, &raw mut (*new_slot).value, &raw mut (*old_slot).value);
        }
        Self::destroy_6ee0(alloc_, old_slot);
        is_relocatable
    }
}

impl map_slot_policy_usize_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_pair_const_usize_i32(
        alloc_: *mut allocator_pair_const_usize_i32,
        new_slot: *mut map_slot_type_usize_i32,
        old_slot: *mut map_slot_type_usize_i32,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_pair_const_usize_i32(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_const_usize_i32>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_usize_i32::value {
            allocator_traits_allocator_pair_const_usize_i32::construct_pair_usize_i32_pair_usize_i32_0(
                *alloc_,
                (*new_slot).mutable_value(),
                *(*old_slot).mutable_value(),
            );
        } else {
            allocator_traits_allocator_pair_const_usize_i32::construct_7ebc(
                *alloc_,
                &raw mut (*new_slot).value,
                (*old_slot).value,
            );
        }
        is_relocatable
    }
}

impl map_slot_policy_SnapshotScopeId_3021 {
    #[inline]
    pub unsafe fn transfer_0073(
        alloc_: *mut allocator_2d65,
        new_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
        old_slot: *mut map_slot_type_SnapshotScopeId_9cc0,
    ) -> true_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: true_type = rt::zeroed!(true_type);
        Self::emplace(new_slot);
        if is_relocatable.__Cr_to_bool_const_2a3e1() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder_e5c2(&raw mut (*new_slot).value) as *mut rt::c_void,
                &raw mut (*old_slot).value as *const rt::c_void,
                size_of::<pair_7fba>(),
            );
            return is_relocatable;
        }
        if IsLayoutCompatible_SnapshotScopeId_2f2e::value {
            allocator_traits_0ce9::construct_63ff(*alloc_, (*new_slot).mutable_value(), *(*old_slot).mutable_value());
        } else {
            allocator_traits_0ce9::construct_7288(*alloc_, &raw mut (*new_slot).value, (*old_slot).value);
        }
        is_relocatable
    }
}

// Variadic arguments hash function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_46bd6 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_HashElement_Hash_1_0_8d4a9 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_Hash_FastTypeIdType_1_0 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_Hash_DictionaryEntry_string_1_0 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_9783 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_583b {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_586e {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_Hash_u8_1_0 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_Hash_u16_1_0 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_Hash_SnapshotScopeId_1_0 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_StateHash_0_8 {
    pub seed: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashElement_PrefilterHash_0_8 {
    pub seed: usize,
}

impl container_internal_HashElement_Hash_1_0_46bd6 {
    #[inline]
    pub unsafe fn new(h: HashEq_State_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl container_internal_HashElement_Hash_1_0_8d4a9 {
    #[inline]
    pub unsafe fn new(h: HashEq_Regexp_ptr_Hash, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_Hash_FastTypeIdType_1_0 {
    #[inline]
    pub unsafe fn new(h: Hash_FastTypeIdType, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_Hash_DictionaryEntry_string_1_0 {
    #[inline]
    pub unsafe fn new(h: Hash_DictionaryEntry_string, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_9783 {
    #[inline]
    pub unsafe fn new(h: Hash_DictionaryEntry_vector_i32, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_583b {
    #[inline]
    pub unsafe fn new(h: Hash_DictionaryEntry_vector_u8, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_586e {
    #[inline]
    pub unsafe fn new(h: Hash_DictionaryEntry_vector_u16, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_Hash_u8_1_0 {
    #[inline]
    pub unsafe fn new(h: Hash_u8, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_Hash_u16_1_0 {
    #[inline]
    pub unsafe fn new(h: Hash_u16, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_Hash_SnapshotScopeId_1_0 {
    #[inline]
    pub unsafe fn new(h: Hash_SnapshotScopeId, s: usize) -> Self { Self { seed: s } }
}

impl HashElement_StateHash_0_8 {
    #[inline]
    pub unsafe fn new(h: DFA_StateHash, s: usize) -> Self { Self { seed: s >> 8 } }
}

impl HashElement_PrefilterHash_0_8 {
    #[inline]
    pub unsafe fn new(h: PrefilterTree_PrefilterHash, s: usize) -> Self { Self { seed: s >> 8 } }
}

impl container_internal_HashElement_Hash_1_0_46bd6 {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref_i32_ref(
        this: *const Self,
        key: *mut DFA_State,
        p2: *const *mut DFA_State,
        p3: *mut i32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_State_ptr(*(this as *const HashEq_State_ptr_Hash), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_State_ptr(*(this as *const HashEq_State_ptr_Hash), key, (*this).seed)
    }
}

impl container_internal_HashElement_Hash_1_0_8d4a9 {
    #[inline]
    pub unsafe fn call_Regexp_ptr_eceb(
        this: *const Self,
        key: *mut Regexp,
        p2: *const *mut Regexp,
        p3: *mut i32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Regexp_ptr(*(this as *const HashEq_Regexp_ptr_Hash), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_Regexp_ptr(this: *const Self, key: *mut Regexp) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_Regexp_ptr(*(this as *const HashEq_Regexp_ptr_Hash), key, (*this).seed)
    }
}

impl HashElement_StringHash_1_0 {
    #[inline]
    pub unsafe fn call_string_string_ref_pair_fn_fn_ref(
        this: *const Self,
        key: *const string,
        p2: *const string,
        p3: *mut pair_fn_fn,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string(this as *const StringHash, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_c2f6(
        this: *const Self,
        key: *const string,
        p2: *const string,
        p3: *mut unique_ptr_MoveOnlyAny,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string(this as *const StringHash, key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_string_string_ref(this: *const Self, key: *const string, p2: *mut string) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_StringHash_string(this as *const StringHash, key, (*this).seed)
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
        rt::zeroed!(HashWithSeed).hash_f283(*(this as *const Hash_FastTypeIdType), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_FastTypeIdType(this: *const Self, key: FastTypeIdType) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_f283(*(this as *const Hash_FastTypeIdType), key, (*this).seed)
    }
}

impl HashElement_Hash_DictionaryEntry_string_1_0 {
    #[inline]
    pub unsafe fn call_00b3(
        this: *const Self,
        key: *const DictionaryEntry_string,
        p2: *mut DictionaryEntry_string,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_843b(*(this as *const Hash_DictionaryEntry_string), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_string(this: *const Self, key: *const DictionaryEntry_string) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_843b(*(this as *const Hash_DictionaryEntry_string), key, (*this).seed)
    }
}

impl HashElement_9783 {
    #[inline]
    pub unsafe fn call_443b(
        this: *const Self,
        key: *const DictionaryEntry_vector_i32,
        p2: *mut DictionaryEntry_vector_i32,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_6d9d(*(this as *const Hash_DictionaryEntry_vector_i32), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_vector_i32(this: *const Self, key: *const DictionaryEntry_vector_i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_6d9d(*(this as *const Hash_DictionaryEntry_vector_i32), key, (*this).seed)
    }
}

impl HashElement_583b {
    #[inline]
    pub unsafe fn call_9552(
        this: *const Self,
        key: *const DictionaryEntry_vector_u8,
        p2: *mut DictionaryEntry_vector_u8,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_0362(*(this as *const Hash_DictionaryEntry_vector_u8), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_vector_u8(this: *const Self, key: *const DictionaryEntry_vector_u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_0362(*(this as *const Hash_DictionaryEntry_vector_u8), key, (*this).seed)
    }
}

impl HashElement_586e {
    #[inline]
    pub unsafe fn call_8f6e(
        this: *const Self,
        key: *const DictionaryEntry_vector_u16,
        p2: *mut DictionaryEntry_vector_u16,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3736(*(this as *const Hash_DictionaryEntry_vector_u16), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_DictionaryEntry_vector_u16(this: *const Self, key: *const DictionaryEntry_vector_u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_3736(*(this as *const Hash_DictionaryEntry_vector_u16), key, (*this).seed)
    }
}

impl HashElement_Hash_i32_1_0 {
    #[inline]
    pub unsafe fn call_i32_i32_ref_i32_ref(this: *const Self, key: i32, p2: *const i32, p3: *mut i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_i32_i32(*(this as *const Hash_i32), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_i32_i32_ref_fbc4(
        this: *const Self,
        key: i32,
        p2: *const i32,
        p3: *mut vector_ASTNode_ptr,
    ) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_i32_i32(*(this as *const Hash_i32), key, (*this).seed)
    }
}

impl HashElement_Hash_u8_1_0 {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, key: i8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_i8(*(this as *const Hash_u8), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8_u8_ref(this: *const Self, key: u8, p2: *mut u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_u8(*(this as *const Hash_u8), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u8(this: *const Self, key: u8) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u8_u8(*(this as *const Hash_u8), key, (*this).seed)
    }
}

impl HashElement_Hash_u32_1_0 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, key: i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u32_i32(*(this as *const Hash_u32), key, (*this).seed)
    }
}

impl HashElement_Hash_usize_1_0 {
    #[inline]
    pub unsafe fn call_usize_usize_ref_i32_ref(this: *const Self, key: usize, p2: *const usize, p3: *mut i32) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_usize_usize(*(this as *const Hash_usize), key, (*this).seed)
    }
}

impl HashElement_Hash_u16_1_0 {
    #[inline]
    pub unsafe fn call_u16_u16_ref(this: *const Self, key: u16, p2: *mut u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u16_u16(*(this as *const Hash_u16), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_u16(this: *const Self, key: u16) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_Hash_u16_u16(*(this as *const Hash_u16), key, (*this).seed)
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
        rt::zeroed!(HashWithSeed).hash_2735(*(this as *const Hash_SnapshotScopeId), key, (*this).seed)
    }

    #[inline]
    pub unsafe fn call_SnapshotScopeId(this: *const Self, key: SnapshotScopeId) -> usize {
        // TODO(b/384509507): resolve `no header providing
        // "absl::hash_internal::SupportsHashWithSeed" is directly included`.
        // Maybe we should make "internal/hash.h" be a separate library.
        rt::zeroed!(HashWithSeed).hash_2735(*(this as *const Hash_SnapshotScopeId), key, (*this).seed)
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
        (*(this as *const DFA_StateHash)).call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_State_ptr(this: *const Self, key: *mut DFA_State) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const DFA_StateHash)).call(key) ^ (*this).seed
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
        (*(this as *const PrefilterTree_PrefilterHash)).call(key) ^ (*this).seed
    }

    #[inline]
    pub unsafe fn call_Prefilter_ptr(this: *const Self, key: *mut Prefilter) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        (*(this as *const PrefilterTree_PrefilterHash)).call(key) ^ (*this).seed
    }
}

// No arguments function hash function for a specific key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_State_ptr_1_0 {
    pub key: *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_Regexp_ptr_1_0 {
    pub key: *mut Regexp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_StringHash_string_1_0 {
    pub key: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_e643 {
    pub key: FastTypeIdType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_864a {
    pub key: *const DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_20ff {
    pub key: *const DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_d8e6 {
    pub key: *const DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_7208 {
    pub key: *const DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_u8_i8_1_0 {
    pub key: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_u8_u8_1_0 {
    pub key: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_u32_i32_1_0 {
    pub key: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_Hash_u16_u16_1_0 {
    pub key: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_ef0b {
    pub key: SnapshotScopeId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_StateHash_State_ptr_0_8 {
    pub key: *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashKey_PrefilterHash_Prefilter_ptr_0_8 {
    pub key: *mut Prefilter,
}

impl HashKey_Hash_State_ptr_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_46bd6::call_State_ptr(
            &container_internal_HashElement_Hash_1_0_46bd6::new(*(this as *const HashEq_State_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_Regexp_ptr_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        container_internal_HashElement_Hash_1_0_8d4a9::call_Regexp_ptr(
            &container_internal_HashElement_Hash_1_0_8d4a9::new(*(this as *const HashEq_Regexp_ptr_Hash), seed),
            (*this).key,
        )
    }
}

impl HashKey_StringHash_string_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_StringHash_1_0::call_string(
            &HashElement_StringHash_1_0::new(*(this as *const StringHash), seed),
            (*this).key,
        )
    }
}

impl HashKey_e643 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
            &HashElement_Hash_FastTypeIdType_1_0::new(*(this as *const Hash_FastTypeIdType), seed),
            (*this).key,
        )
    }
}

impl HashKey_864a {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
            &HashElement_Hash_DictionaryEntry_string_1_0::new(*(this as *const Hash_DictionaryEntry_string), seed),
            (*this).key,
        )
    }
}

impl HashKey_20ff {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_9783::call_DictionaryEntry_vector_i32(
            &HashElement_9783::new(*(this as *const Hash_DictionaryEntry_vector_i32), seed),
            (*this).key,
        )
    }
}

impl HashKey_d8e6 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_583b::call_DictionaryEntry_vector_u8(
            &HashElement_583b::new(*(this as *const Hash_DictionaryEntry_vector_u8), seed),
            (*this).key,
        )
    }
}

impl HashKey_7208 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_586e::call_DictionaryEntry_vector_u16(
            &HashElement_586e::new(*(this as *const Hash_DictionaryEntry_vector_u16), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_u8_i8_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u8_1_0::call_i8(&HashElement_Hash_u8_1_0::new(*(this as *const Hash_u8), seed), (*this).key)
    }
}

impl HashKey_Hash_u8_u8_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u8_1_0::call_u8(&HashElement_Hash_u8_1_0::new(*(this as *const Hash_u8), seed), (*this).key)
    }
}

impl HashKey_Hash_u32_i32_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u32_1_0::call_i32(
            &HashElement_Hash_u32_1_0::new(*(this as *const Hash_u32), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_u16_u16_1_0 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_u16_1_0::call_u16(
            &HashElement_Hash_u16_1_0::new(*(this as *const Hash_u16), seed),
            (*this).key,
        )
    }
}

impl HashKey_ef0b {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
            &HashElement_Hash_SnapshotScopeId_1_0::new(*(this as *const Hash_SnapshotScopeId), seed),
            (*this).key,
        )
    }
}

impl HashKey_StateHash_State_ptr_0_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_StateHash_0_8::call_State_ptr(
            &HashElement_StateHash_0_8::new(*(this as *const DFA_StateHash), seed),
            (*this).key,
        )
    }
}

impl HashKey_PrefilterHash_Prefilter_ptr_0_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, seed: usize) -> usize {
        HashElement_PrefilterHash_0_8::call_Prefilter_ptr(
            &HashElement_PrefilterHash_0_8::new(*(this as *const PrefilterTree_PrefilterHash), seed),
            (*this).key,
        )
    }
}

impl HashKey_Hash_State_ptr_1_0 {
    // Static version of the above to pass to type erased functions.
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_Regexp_ptr_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_StringHash_string_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_e643 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_864a {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_20ff {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_d8e6 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_7208 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_u8_i8_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_u8_u8_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_u32_i32_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_Hash_u16_u16_1_0 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_ef0b {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_StateHash_State_ptr_0_8 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

impl HashKey_PrefilterHash_Prefilter_ptr_0_8 {
    #[inline]
    pub unsafe fn GetHash(data: *mut rt::c_void, seed: usize) -> usize { Self::call(data as *const Self, seed) }
}

// Variadic arguments equality function that ignore the rest of the arguments.
// Useful for usage with policy traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_FastTypeIdType_9acc {
    pub rhs: FastTypeIdType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_i8_equal_to_u8 {
    pub rhs: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_5e64 {
    pub rhs: *const DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_c743 {
    pub rhs: *const DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_0d02 {
    pub rhs: *const DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_106c {
    pub rhs: *const DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_i32_equal_to_u32 {
    pub rhs: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_State_ptr_Eq {
    pub rhs: *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_State_ptr_StateEqual {
    pub rhs: *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Prefilter_ptr_PrefilterEqual {
    pub rhs: *mut Prefilter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_Regexp_ptr_Eq {
    pub rhs: *mut Regexp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_u8_equal_to_u8 {
    pub rhs: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_u16_equal_to_u16 {
    pub rhs: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualElement_SnapshotScopeId_b327 {
    pub rhs: SnapshotScopeId,
}

impl EqualElement_FastTypeIdType_9acc {
    #[inline]
    pub unsafe fn call_FastTypeIdType_1318(
        this: *const Self,
        lhs: FastTypeIdType,
        p2: *const FastTypeIdType,
        p3: *mut Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> bool {
        (*(this as *const equal_to_FastTypeIdType)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_i8_equal_to_u8 {
    #[inline]
    pub unsafe fn call_u8_u8_ref(mut self, lhs: u8, p2: *mut u8) -> bool {
        (*(&raw mut self as *const equal_to_u8)).call(lhs, self.rhs as u8)
    }
}

impl EqualElement_5e64 {
    #[inline]
    pub unsafe fn call_27c5(
        this: *const Self,
        lhs: *const DictionaryEntry_string,
        p2: *mut DictionaryEntry_string,
    ) -> bool {
        (*(this as *const equal_to_DictionaryEntry_string)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_c743 {
    #[inline]
    pub unsafe fn call_3314(
        this: *const Self,
        lhs: *const DictionaryEntry_vector_i32,
        p2: *mut DictionaryEntry_vector_i32,
    ) -> bool {
        (*(this as *const equal_to_DictionaryEntry_vector_i32)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_0d02 {
    #[inline]
    pub unsafe fn call_ba04(
        this: *const Self,
        lhs: *const DictionaryEntry_vector_u8,
        p2: *mut DictionaryEntry_vector_u8,
    ) -> bool {
        (*(this as *const equal_to_DictionaryEntry_vector_u8)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_106c {
    #[inline]
    pub unsafe fn call_8892(
        this: *const Self,
        lhs: *const DictionaryEntry_vector_u16,
        p2: *mut DictionaryEntry_vector_u16,
    ) -> bool {
        (*(this as *const equal_to_DictionaryEntry_vector_u16)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_i32_equal_to_i32 {
    #[inline]
    pub unsafe fn call_i32_i32_ref_i32_ref(this: *const Self, lhs: i32, p2: *const i32, p3: *mut i32) -> bool {
        (*(this as *const equal_to_i32)).call(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_i32_i32_ref_0d4a(
        this: *const Self,
        lhs: i32,
        p2: *const i32,
        p3: *mut vector_ASTNode_ptr,
    ) -> bool {
        (*(this as *const equal_to_i32)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_i32_equal_to_u32 {
    #[inline]
    pub unsafe fn call_u32_u32_ref(mut self, lhs: u32, p2: *mut u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(lhs, self.rhs as u32)
    }
}

impl EqualElement_State_ptr_Eq {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref_i32_ref(
        this: *const Self,
        lhs: *mut DFA_State,
        p2: *const *mut DFA_State,
        p3: *mut i32,
    ) -> bool {
        (*(this as *const HashEq_State_ptr_Eq)).call_State_ptr_State_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_State_ptr_StateEqual {
    #[inline]
    pub unsafe fn call_State_ptr_State_ptr_ref(mut self, lhs: *mut DFA_State, p2: *mut *mut DFA_State) -> bool {
        (*(&raw mut self as *const DFA_StateEqual)).call(lhs, self.rhs)
    }
}

impl EqualElement_Prefilter_ptr_PrefilterEqual {
    #[inline]
    pub unsafe fn call_Prefilter_ptr_Prefilter_ptr_ref(mut self, lhs: *mut Prefilter, p2: *mut *mut Prefilter) -> bool {
        (*(&raw mut self as *const PrefilterTree_PrefilterEqual)).call(lhs, self.rhs)
    }
}

impl EqualElement_Regexp_ptr_Eq {
    #[inline]
    pub unsafe fn call_Regexp_ptr_0531(
        this: *const Self,
        lhs: *mut Regexp,
        p2: *const *mut Regexp,
        p3: *mut i32,
    ) -> bool {
        (*(this as *const HashEq_Regexp_ptr_Eq)).call_Regexp_ptr_Regexp_ptr(lhs, (*this).rhs)
    }
}

impl EqualElement_string_StringEq {
    #[inline]
    pub unsafe fn call_string_string_ref_pair_fn_fn_ref(
        this: *const Self,
        lhs: *const string,
        p2: *const string,
        p3: *mut pair_fn_fn,
    ) -> bool {
        let a_1 = string::to_string_view(lhs);
        let a_2 = string::to_string_view((*this).rhs);
        (*(this as *const StringEq)).call(a_1, a_2)
    }

    #[inline]
    pub unsafe fn call_string_string_ref(this: *const Self, lhs: *const string, p2: *mut string) -> bool {
        let a_1 = string::to_string_view(lhs);
        let a_2 = string::to_string_view((*this).rhs);
        (*(this as *const StringEq)).call(a_1, a_2)
    }
}

impl EqualElement_string_view_StringEq {
    #[inline]
    pub unsafe fn call_string_string_ref_pair_fn_fn_ref(
        this: *const Self,
        lhs: *const string,
        p2: *const string,
        p3: *mut pair_fn_fn,
    ) -> bool {
        let a_1 = string::to_string_view(lhs);
        (*(this as *const StringEq)).call(a_1, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_string_9db5(
        this: *const Self,
        lhs: *const string,
        p2: *const string,
        p3: *mut unique_ptr_MoveOnlyAny,
    ) -> bool {
        let a_1 = string::to_string_view(lhs);
        (*(this as *const StringEq)).call(a_1, (*this).rhs)
    }

    #[inline]
    pub unsafe fn call_string_string_ref(this: *const Self, lhs: *const string, p2: *mut string) -> bool {
        let a_1 = string::to_string_view(lhs);
        (*(this as *const StringEq)).call(a_1, (*this).rhs)
    }
}

impl EqualElement_u8_equal_to_u8 {
    #[inline]
    pub unsafe fn call_u8_u8_ref(this: *const Self, lhs: u8, p2: *mut u8) -> bool {
        (*(this as *const equal_to_u8)).call(lhs, (*this).rhs)
    }
}

impl EqualElement_usize_equal_to_usize {
    #[inline]
    pub unsafe fn call_usize_usize_ref_i32_ref(this: *const Self, lhs: usize, p2: *const usize, p3: *mut i32) -> bool {
        (*(this as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(lhs, (*this).rhs)
    }
}

impl EqualElement_u16_equal_to_u16 {
    #[inline]
    pub unsafe fn call_u16_u16_ref(this: *const Self, lhs: u16, p2: *mut u16) -> bool {
        (*(this as *const equal_to_u16)).call(lhs, (*this).rhs)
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
        (*(this as *const equal_to_SnapshotScopeId)).call(lhs, (*this).rhs)
    }
}

// Type erased function to apply `Fn` to data inside of the `slot`.
// The data is expected to have type `T`.
pub unsafe fn TypeErasedApplyToSlotFn_Hash_State_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_State_ptr_Hash;
    container_internal_HashElement_Hash_1_0_46bd6::call_State_ptr(
        &container_internal_HashElement_Hash_1_0_46bd6::new(*f, seed),
        *(slot as *const *mut DFA_State),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_Regexp_ptr_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const HashEq_Regexp_ptr_Hash;
    container_internal_HashElement_Hash_1_0_8d4a9::call_Regexp_ptr(
        &container_internal_HashElement_Hash_1_0_8d4a9::new(*f, seed),
        *(slot as *const *mut Regexp),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_a497(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_FastTypeIdType;
    HashElement_Hash_FastTypeIdType_1_0::call_FastTypeIdType(
        &HashElement_Hash_FastTypeIdType_1_0::new(*f, seed),
        *(slot as *const FastTypeIdType),
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_f815(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_DictionaryEntry_string;
    HashElement_Hash_DictionaryEntry_string_1_0::call_DictionaryEntry_string(
        &HashElement_Hash_DictionaryEntry_string_1_0::new(*f, seed),
        slot as *const DictionaryEntry_string,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_16c0(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_DictionaryEntry_vector_i32;
    HashElement_9783::call_DictionaryEntry_vector_i32(
        &HashElement_9783::new(*f, seed),
        slot as *const DictionaryEntry_vector_i32,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_bbe5(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_DictionaryEntry_vector_u8;
    HashElement_583b::call_DictionaryEntry_vector_u8(
        &HashElement_583b::new(*f, seed),
        slot as *const DictionaryEntry_vector_u8,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_2213(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_DictionaryEntry_vector_u16;
    HashElement_586e::call_DictionaryEntry_vector_u16(
        &HashElement_586e::new(*f, seed),
        slot as *const DictionaryEntry_vector_u16,
    )
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_u8_u8_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash_u8;
    HashElement_Hash_u8_1_0::call_u8(&HashElement_Hash_u8_1_0::new(*f, seed), *(slot as *const u8))
}

pub unsafe fn TypeErasedApplyToSlotFn_Hash_u16_u16_1_0(
    fn_: *const rt::c_void,
    slot: *mut rt::c_void,
    seed: usize,
) -> usize {
    let f = fn_ as *const Hash_u16;
    HashElement_Hash_u16_1_0::call_u16(&HashElement_Hash_u16_1_0::new(*f, seed), *(slot as *const u16))
}

pub unsafe fn TypeErasedApplyToSlotFn_1419(fn_: *const rt::c_void, slot: *mut rt::c_void, seed: usize) -> usize {
    let f = fn_ as *const Hash_SnapshotScopeId;
    HashElement_Hash_SnapshotScopeId_1_0::call_SnapshotScopeId(
        &HashElement_Hash_SnapshotScopeId_1_0::new(*f, seed),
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
        &HashElement_StateHash_0_8::new(*f, seed),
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
        &HashElement_PrefilterHash_0_8::new(*f, seed),
        *(slot as *const *mut Prefilter),
    )
}
