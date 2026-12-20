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
// -----------------------------------------------------------------------------
// File: flat_hash_set.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_set<T>` is an unordered associative container designed to
// be a more efficient replacement for `std::unordered_set`. Like
// `unordered_set`, search, insertion, and deletion of set elements can be done
// as an `O(1)` operation. However, `flat_hash_set` (and other unordered
// associative containers known as the collection of Abseil "Swiss tables")
// contain other optimizations that result in both memory and computation
// advantages.
//
// In most cases, your default choice for a hash set should be a set of type
// `flat_hash_set`.
//
// `flat_hash_set` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_set.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::compiler::turboshaft::index::V_None_;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::__functional::operations::{equal_to_V_None_, equal_to_u32};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_NormalPage_ptr_7e188, allocator_9bdd, allocator_HeapObjectHeader_ptr, allocator_Isolate_ptr,
    allocator_Tagged_String_, allocator_VirtualObject_ptr, allocator_const_AstRawString_ptr,
    allocator_const_HeapObjectHeader_ptr, allocator_const_PackNode_ptr, allocator_i32,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_NormalPage_ptr_449aa, allocator_traits_728c,
    allocator_traits_ZoneAllocator_BasicBlock_ptr, allocator_traits_ZoneAllocator_DeoptFrame_ptr,
    allocator_traits_ZoneAllocator_Phi_ptr, allocator_traits_ZoneAllocator_V_None_,
    allocator_traits_ZoneAllocator_ValueNode_ptr, allocator_traits_ZoneAllocator_u32,
    allocator_traits_allocator_HeapObjectHeader_ptr, allocator_traits_allocator_Isolate_ptr,
    allocator_traits_allocator_Tagged_String_, allocator_traits_allocator_VirtualObject_ptr,
    allocator_traits_allocator_const_AstRawString_ptr, allocator_traits_allocator_const_PackNode_ptr,
    allocator_traits_allocator_i32, allocator_traits_bc0e,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_iterator_bool_2be56, __Cr_pair_iterator_bool_38c01, __Cr_pair_iterator_bool_3e157,
    __Cr_pair_iterator_bool_460a8, __Cr_pair_iterator_bool_5332e, __Cr_pair_iterator_bool_5d312,
    __Cr_pair_iterator_bool_6c164, __Cr_pair_iterator_bool_6f620, __Cr_pair_iterator_bool_803b8,
    __Cr_pair_iterator_bool_8f7e4, __Cr_pair_iterator_bool_9b51b, __Cr_pair_iterator_bool_9ee59,
    __Cr_pair_iterator_bool_a01dd, __Cr_pair_iterator_bool_a4678, __Cr_pair_iterator_bool_b7317,
    __Cr_pair_iterator_bool_f9c16,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_008e, DecomposeValue_03ad, DecomposeValue_04f6, DecomposeValue_0de5, DecomposeValue_12ba,
    DecomposeValue_13c1, DecomposeValue_16e2, DecomposeValue_202e, DecomposeValue_224d, DecomposeValue_2322,
    DecomposeValue_2406, DecomposeValue_252e, DecomposeValue_25ff, DecomposeValue_286c, DecomposeValue_3144,
    DecomposeValue_396b, DecomposeValue_3c63, DecomposeValue_43c6, DecomposeValue_4463, DecomposeValue_4cd5,
    DecomposeValue_4f96, DecomposeValue_59b3, DecomposeValue_67c8, DecomposeValue_6b10, DecomposeValue_6be3,
    DecomposeValue_6c5e, DecomposeValue_6f28, DecomposeValue_7363, DecomposeValue_7e5b, DecomposeValue_7f49,
    DecomposeValue_9083, DecomposeValue_9e51, DecomposeValue_EmplaceDecomposable_Isolate_ptr,
    DecomposeValue_EmplaceDecomposable_V_None__ref, DecomposeValue_EmplaceDecomposable_i32,
    DecomposeValue_EmplaceDecomposable_u32, DecomposeValue_HashElement_Hash_1_0_Phi_ptr_ref,
    DecomposeValue_HashElement_Hash_i32_1_0_i32_ref, DecomposeValue_HashElement_Hash_u32_1_0_u32_ref,
    DecomposeValue_InsertSlot_0_i32_ref, DecomposeValue_a8ef, DecomposeValue_a93d, DecomposeValue_b31e,
    DecomposeValue_b3c5, DecomposeValue_b64c, DecomposeValue_c0cc, DecomposeValue_c2ae, DecomposeValue_c38e,
    DecomposeValue_c41d, DecomposeValue_ca52, DecomposeValue_d2bc, DecomposeValue_dc56, DecomposeValue_e139,
    DecomposeValue_e18c, DecomposeValue_e4a9, DecomposeValue_ea72, DecomposeValue_fb9f, DecomposeValue_fbf0,
    EqualElement_8a38, EqualElement_BasicBlock_ptr_Eq, EqualElement_DeoptFrame_ptr_Eq, EqualElement_Isolate_ptr_Eq,
    EqualElement_NormalPage_ptr_Eq, EqualElement_Tagged_JSObject_KeyEqualSafe,
    EqualElement_Tagged_String__KeyEqualSafe, EqualElement_V_None__equal_to_V_None_, EqualElement_ValueNode_ptr_Eq,
    EqualElement_cf3e, EqualElement_const_AstRawString_ptr_Eq, EqualElement_const_HeapObjectHeader_ptr_Eq,
    EqualElement_const_PackNode_ptr_Eq, EqualElement_d6a8, EqualElement_i32_equal_to_i32,
    EqualElement_u32_equal_to_u32, HashElement_Hash_V_None__1_0, HashElement_Hash_i32_1_0, HashElement_Hash_u32_1_0,
    HashElement_Hasher_0_8,
    container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_011a2,
    container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_9a7a3,
    container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93a09,
    container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a, container_internal_EqualElement_Phi_ptr_Eq_05d36,
    container_internal_EqualElement_Phi_ptr_Eq_96889, container_internal_EqualElement_VirtualObject_ptr_Eq_9908f,
    container_internal_HashElement_Hash_1_0_07abe, container_internal_HashElement_Hash_1_0_241d2,
    container_internal_HashElement_Hash_1_0_457fd, container_internal_HashElement_Hash_1_0_9424b,
    container_internal_HashElement_Hash_1_0_952bd, container_internal_HashElement_Hash_1_0_a3f6a,
    container_internal_HashElement_Hash_1_0_b9468, container_internal_HashElement_Hash_1_0_baffa,
    container_internal_HashElement_Hash_1_0_bc3d7, container_internal_HashElement_Hash_1_0_f71ed,
    container_internal_HashElement_Hash_1_0_fbe20,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EraseIf_9699, raw_hash_set_1128, raw_hash_set_1128_EmplaceDecomposable, raw_hash_set_2503,
    raw_hash_set_2503_EmplaceDecomposable, raw_hash_set_2ab8, raw_hash_set_2ab8_EmplaceDecomposable, raw_hash_set_3a4d,
    raw_hash_set_3a4d_EmplaceDecomposable, raw_hash_set_4141, raw_hash_set_4141_EmplaceDecomposable, raw_hash_set_4215,
    raw_hash_set_4215_EmplaceDecomposable, raw_hash_set_7646, raw_hash_set_7646_EmplaceDecomposable, raw_hash_set_80a2,
    raw_hash_set_80a2_EmplaceDecomposable, raw_hash_set_8795, raw_hash_set_8795_EmplaceDecomposable, raw_hash_set_8a44,
    raw_hash_set_8a44_EmplaceDecomposable, raw_hash_set_9600, raw_hash_set_9600_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_Isolate_ptr, raw_hash_set_FlatHashSetPolicy_Isolate_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_NormalPage_ptr, raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_i32, raw_hash_set_FlatHashSetPolicy_i32_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0, raw_hash_set_b627, raw_hash_set_b627_EmplaceDecomposable,
    raw_hash_set_e1cd, raw_hash_set_e1cd_EmplaceDecomposable,
};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{Hash_V_None_, Hash_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_base::HeapBase_FilterSampledObjects_Lambda;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, Phi, ValueNode, VirtualObject};
use crate::src::objects::tagged::{
    Tagged_CppGCManagedBase, Tagged_CppHeapExternalObject, Tagged_ExternalString, Tagged_JSObject, Tagged_String_,
    Tagged_ea67,
};
use crate::src::zone::zone_allocator::{
    ZoneAllocator_DeoptFrame_ptr, ZoneAllocator_Phi_ptr, ZoneAllocator_V_None_, ZoneAllocator_ValueNode_ptr,
    ZoneAllocator_u32, internal_ZoneAllocator_BasicBlock_ptr_34ff7,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_BasicBlock_ptr_Eq, HashEq_BasicBlock_ptr_Hash, HashEq_DeoptFrame_ptr_Eq, HashEq_DeoptFrame_ptr_Hash,
    HashEq_Phi_ptr_Eq, HashEq_Phi_ptr_Hash, HashEq_ValueNode_ptr_Eq, HashEq_ValueNode_ptr_Hash,
};

// -----------------------------------------------------------------------------
// absl::flat_hash_set
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_set<T>` is an unordered associative container which has
// been optimized for both speed and memory footprint in most common use cases.
// Its interface is similar to that of `std::unordered_set<T>` with the
// following notable differences:
//
// * Requires keys that are MoveConstructible
// * Supports heterogeneous lookup, through `find()` and `insert()`, provided
//   that the set is provided a compatible heterogeneous hashing function and
//   equality operator. See below for details.
// * Invalidates any references and pointers to elements within the table after
//   `rehash()` and when the table is moved.
// * Contains a `capacity()` member function indicating the number of element
//   slots (open, deleted, and empty) within the hash set.
// * Returns `void` from the `erase(iterator)` overload.
// * Constructors accept reservation size as an optional argument instead of
//   bucket count. Reservation size is the number of elements that fits in the
//   set before rehash.
// * insert/emplace and other modification functions return special iterator
//   that doesn't support iteration. std::next(it) for such iterators would
//   always point to the end().
//
// By default, `flat_hash_set` uses the `absl::Hash` hashing framework. All
// fundamental and Abseil types that support the `absl::Hash` framework have a
// compatible equality operator for comparing insertions into `flat_hash_set`.
// If your type is not yet supported by the `absl::Hash` framework, see
// absl/hash/hash.h for information on extending Abseil hashing to user-defined
// types.
//
// Using `absl::flat_hash_set` at interface boundaries in dynamically loaded
// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
// be randomized across dynamically loaded libraries.
//
// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
// parameters can be used or `T` should have public inner types
// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
// well-formed. Both types are basically functors:
// * `Hash` should support `size_t operator()(U val) const` that returns a hash
// for the given `val`.
// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
// if `lhs` is equal to `rhs`.
//
// In most cases `T` needs only to provide the `absl_container_hash`. In this
// case `std::equal_to<void>` will be used instead of `eq` part.
//
// NOTE: A `flat_hash_set` stores its keys directly inside its implementation
// array to avoid memory indirection. Because a `flat_hash_set` is designed to
// move data when rehashed, set keys will not retain pointer stability. If you
// require pointer stability, consider using
// `absl::flat_hash_set<std::unique_ptr<T>>`. If your type is not moveable and
// you require pointer stability, consider `absl::node_hash_set` instead.
//
// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
//  * Iteration takes O(capacity) time, not O(size).
//  * erase() slows down begin() and ++iterator.
//  * Capacity only shrinks on rehash() or clear() -- not on erase().
//
// Example:
//
//   // Create a flat hash set of three strings
//   absl::flat_hash_set<std::string> ducks =
//     {"huey", "dewey", "louie"};
//
//   // Insert a new element into the flat hash set
//   ducks.insert("donald");
//
//   // Force a rehash of the flat hash set
//   ducks.rehash(0);
//
//   // See if "dewey" is present
//   if (ducks.contains("dewey")) {
//     std::cout << "We found dewey!" << std::endl;
//   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_d04b {
    pub base: raw_hash_set_8795,
}

impl flat_hash_set_d04b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_8795::dtor(this as *mut raw_hash_set_8795); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_edcb {
    pub base: raw_hash_set_e1cd,
}

impl flat_hash_set_edcb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_e1cd::dtor(this as *mut raw_hash_set_e1cd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_d6c5 {
    pub base: raw_hash_set_2503,
}

impl rt::Destroy for flat_hash_set_d6c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_d6c5) { flat_hash_set_d6c5::dtor(this) }
}

impl flat_hash_set_d6c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_2503::dtor(this as *mut raw_hash_set_2503); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_c5c4 {
    pub base: raw_hash_set_b627,
}

impl rt::Destroy for flat_hash_set_c5c4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_c5c4) { flat_hash_set_c5c4::dtor(this) }
}

impl flat_hash_set_c5c4 {
    #[inline]
    pub unsafe fn new_flat_hash_set_c5c4_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_set_b627::new_raw_hash_set_b627_ref(p1 as *mut raw_hash_set_b627) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_set_b627::op_assign(this as *mut raw_hash_set_b627, p1 as *mut raw_hash_set_b627);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_b627::dtor(this as *mut raw_hash_set_b627); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_i32_Hash_i32_e113 {
    pub base: raw_hash_set_FlatHashSetPolicy_i32,
}

impl rt::Destroy for flat_hash_set_i32_Hash_i32_e113 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_i32_Hash_i32_e113) { flat_hash_set_i32_Hash_i32_e113::dtor(this) }
}

impl flat_hash_set_i32_Hash_i32_e113 {
    #[inline]
    pub unsafe fn new_flat_hash_set_i32_Hash_i32_e113_ref(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set_FlatHashSetPolicy_i32::new_raw_hash_set_FlatHashSetPolicy_i32_ref(
                p1 as *mut raw_hash_set_FlatHashSetPolicy_i32,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        raw_hash_set_FlatHashSetPolicy_i32::ctor(
            this as *mut raw_hash_set_FlatHashSetPolicy_i32,
            p1 as *const raw_hash_set_FlatHashSetPolicy_i32,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_i32::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_u32_Hash_u32_bae3 {
    pub base: raw_hash_set_1128,
}

impl flat_hash_set_u32_Hash_u32_bae3 {
    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, p1: usize, p2: Hash_u32, p3: equal_to_u32, p4: ZoneAllocator_u32) {
        raw_hash_set_1128::ctor_usize(this as *mut raw_hash_set_1128, p1, p2, p3, p4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_Isolate_ptr_Hash_fdf1 {
    pub base: raw_hash_set_FlatHashSetPolicy_Isolate_ptr,
}

impl flat_hash_set_Isolate_ptr_Hash_fdf1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_Isolate_ptr::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_Isolate_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_NormalPage_ptr_31cc {
    pub base: raw_hash_set_FlatHashSetPolicy_NormalPage_ptr,
}

impl flat_hash_set_NormalPage_ptr_31cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::dtor(this as *mut raw_hash_set_FlatHashSetPolicy_NormalPage_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_Tagged_String__fe0a {
    pub base: raw_hash_set_2ab8,
}

impl flat_hash_set_Tagged_String__fe0a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_2ab8::dtor(this as *mut raw_hash_set_2ab8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_3723 {
    pub base: raw_hash_set_9600,
}

impl rt::Destroy for flat_hash_set_3723 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_3723) { flat_hash_set_3723::dtor(this) }
}

impl flat_hash_set_3723 {
    #[inline]
    pub unsafe fn new_flat_hash_set_3723_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_set_9600::new_raw_hash_set_9600_ref(p1 as *mut raw_hash_set_9600) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_9600::dtor(this as *mut raw_hash_set_9600); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_V_None__bd4c {
    pub base: raw_hash_set_3a4d,
}

impl flat_hash_set_V_None__bd4c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_V_None_, p3: equal_to_V_None_, p4: ZoneAllocator_V_None_) {
        raw_hash_set_3a4d::ctor(this as *mut raw_hash_set_3a4d, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_3a4d::dtor(this as *mut raw_hash_set_3a4d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_BasicBlock_ptr_bb95 {
    pub base: raw_hash_set_4215,
}

impl flat_hash_set_BasicBlock_ptr_bb95 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self { Self { base: raw_hash_set_4215::new(p1 as *mut raw_hash_set_4215) } }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_BasicBlock_ptr_Hash,
        p3: HashEq_BasicBlock_ptr_Eq,
        p4: internal_ZoneAllocator_BasicBlock_ptr_34ff7,
    ) {
        raw_hash_set_4215::ctor(this as *mut raw_hash_set_4215, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_4215::dtor(this as *mut raw_hash_set_4215); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_DeoptFrame_ptr_3a4e {
    pub base: raw_hash_set_4141,
}

impl flat_hash_set_DeoptFrame_ptr_3a4e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_DeoptFrame_ptr_Hash,
        p3: HashEq_DeoptFrame_ptr_Eq,
        p4: ZoneAllocator_DeoptFrame_ptr,
    ) {
        raw_hash_set_4141::ctor(this as *mut raw_hash_set_4141, p1, p2, p3, p4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_Phi_ptr_Hash_Eq_c5dd {
    pub base: raw_hash_set_7646,
}

impl flat_hash_set_Phi_ptr_Hash_Eq_c5dd {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self { Self { base: raw_hash_set_7646::new(p1 as *mut raw_hash_set_7646) } }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Phi_ptr_Hash,
        p3: HashEq_Phi_ptr_Eq,
        p4: ZoneAllocator_Phi_ptr,
    ) {
        raw_hash_set_7646::ctor(this as *mut raw_hash_set_7646, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_7646::dtor(this as *mut raw_hash_set_7646); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_ValueNode_ptr_47b4 {
    pub base: raw_hash_set_80a2,
}

impl flat_hash_set_ValueNode_ptr_47b4 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self { Self { base: raw_hash_set_80a2::new(p1 as *mut raw_hash_set_80a2) } }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_ValueNode_ptr_Hash,
        p3: HashEq_ValueNode_ptr_Eq,
        p4: ZoneAllocator_ValueNode_ptr,
    ) {
        raw_hash_set_80a2::ctor(this as *mut raw_hash_set_80a2, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_80a2::dtor(this as *mut raw_hash_set_80a2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set_be8d {
    pub base: raw_hash_set_8a44,
}

impl rt::Destroy for flat_hash_set_be8d {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_be8d) { flat_hash_set_be8d::dtor(this) }
}

impl flat_hash_set_be8d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_set_8a44::dtor(this as *mut raw_hash_set_8a44); }
}

impl flat_hash_set_d04b {
    // Constructors and Assignment Operators
    //
    // A flat_hash_set supports the same overload set as `std::unordered_set`
    // for construction and assignment:
    //
    // *  Default constructor
    //
    //    // No allocation for the table's elements is made.
    //    absl::flat_hash_set<std::string> set1;
    //
    // * Initializer List constructor
    //
    //   absl::flat_hash_set<std::string> set2 =
    //       {{"huey"}, {"dewey"}, {"louie"},};
    //
    // * Copy constructor
    //
    //   absl::flat_hash_set<std::string> set3(set2);
    //
    // * Copy assignment operator
    //
    //   // Hash functor and Comparator are copied as well
    //   absl::flat_hash_set<std::string> set4;
    //   set4 = set3;
    //
    // * Move constructor
    //
    //   // Move is guaranteed efficient
    //   absl::flat_hash_set<std::string> set5(std::move(set4));
    //
    //   // After the move, set4 is in a valid but unspecified state. The only
    //   // operations guaranteed to be safe on a moved-from set are destruction,
    //   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    //   // iteration) results in undefined behavior.
    //
    // * Move assignment operator
    //
    //   // May be efficient if allocators are compatible
    //   absl::flat_hash_set<std::string> set6;
    //   set6 = std::move(set5);
    //
    //   // Same moved-from guarantees apply to set5 after this operation.
    //
    // * Range constructor
    //
    //   std::vector<std::string> v = {"a", "b"};
    //   absl::flat_hash_set<std::string> set7(v.begin(), v.end());
    //
    // * from_range constructor (C++23)
    //
    //   std::vector<std::string> v = {"a", "b"};
    //   absl::flat_hash_set<std::string> set8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_8795::new() } }
}

impl flat_hash_set_edcb {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_e1cd::new() } }
}

impl flat_hash_set_d6c5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_2503::new() } }
}

impl flat_hash_set_c5c4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_b627::new() } }
}

impl flat_hash_set_i32_Hash_i32_e113 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_i32::new() } }
}

impl flat_hash_set_Isolate_ptr_Hash_fdf1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_Isolate_ptr::new() } }
}

impl flat_hash_set_NormalPage_ptr_31cc {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::new() } }
}

impl flat_hash_set_Tagged_String__fe0a {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_2ab8::new() } }
}

impl flat_hash_set_3723 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_9600::new() } }
}

impl flat_hash_set_be8d {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_8a44::new() } }
}

// erase_if(flat_hash_set<>, Pred)
//
// Erases all elements that satisfy the predicate `pred` from the container `c`.
// Returns the number of erased elements.
pub unsafe fn erase_if_e1f1(c: *mut flat_hash_set_c5c4, mut pred: HeapBase_FilterSampledObjects_Lambda) -> usize {
    EraseIf_9699(&raw mut pred, c as *mut raw_hash_set_b627)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_const_HeapObjectHeader_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_const_AstRawString_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_const_PackNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_HeapObjectHeader_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_NormalPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_Tagged_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_f50e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_V_None_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_DeoptFrame_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_Phi_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy_VirtualObject_ptr {
    pub _empty: u8,
}

impl FlatHashSetPolicy_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn construct_647c(
        alloc_: *mut allocator_const_HeapObjectHeader_ptr,
        slot: *mut *const HeapObjectHeader,
        args: *const HeapObjectHeader,
    ) {
        allocator_traits_bc0e::construct_f244(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_14c7(
        alloc_: *mut allocator_const_HeapObjectHeader_ptr,
        slot: *mut *const HeapObjectHeader,
        args: *mut HeapObjectHeader,
    ) {
        allocator_traits_bc0e::construct_e3c8(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn construct_3068(
        alloc_: *mut allocator_const_AstRawString_ptr,
        slot: *mut *const AstRawString,
        args: *const AstRawString,
    ) {
        allocator_traits_allocator_const_AstRawString_ptr::construct_81ce(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_const_PackNode_ptr {
    #[inline]
    pub unsafe fn construct_2842(
        alloc_: *mut allocator_const_PackNode_ptr,
        slot: *mut *const PackNode,
        args: *const PackNode,
    ) {
        allocator_traits_allocator_const_PackNode_ptr::construct_de64(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn construct_e691(
        alloc_: *mut allocator_HeapObjectHeader_ptr,
        slot: *mut *mut HeapObjectHeader,
        args: *mut HeapObjectHeader,
    ) {
        allocator_traits_allocator_HeapObjectHeader_ptr::construct_f5af(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn construct_allocator_i32_i32_ref(alloc_: *mut allocator_i32, slot: *mut i32, args: i32) {
        allocator_traits_allocator_i32::__Cr_construct_i32_i32_ref_0_allocator_i32_ref_i32_ptr_i32_ref_361_1a450(
            *alloc_, slot, args,
        );
    }

    #[inline]
    pub unsafe fn construct_allocator_i32_i32(alloc_: *mut allocator_i32, slot: *mut i32, args: i32) {
        allocator_traits_allocator_i32::construct_i32_i32_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_u32_u32(alloc_: *mut ZoneAllocator_u32, slot: *mut u32, args: u32) {
        allocator_traits_ZoneAllocator_u32::construct_u32_u32_0(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn construct_83b9(alloc_: *mut allocator_Isolate_ptr, slot: *mut *mut Isolate, args: *mut Isolate) {
        allocator_traits_allocator_Isolate_ptr::construct_Isolate_ptr_Isolate_ptr_0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn construct_d772(
        alloc_: *mut __Cr_allocator_NormalPage_ptr_7e188,
        slot: *mut *mut NormalPage,
        args: *mut NormalPage,
    ) {
        __Cr_allocator_traits_allocator_NormalPage_ptr_449aa::construct_NormalPage_ptr_NormalPage_ptr_0(
            *alloc_, slot, args,
        );
    }
}

impl FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn construct_b5e4(
        alloc_: *mut allocator_Tagged_String_,
        slot: *mut Tagged_String_,
        args: Tagged_String_,
    ) {
        allocator_traits_allocator_Tagged_String_::construct_Tagged_String__Tagged_String__0(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_f50e {
    #[inline]
    pub unsafe fn construct_190f(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_CppGCManagedBase) {
        allocator_traits_728c::construct_29ce(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_afd6(
        alloc_: *mut allocator_9bdd,
        slot: *mut Tagged_ea67,
        args: Tagged_CppHeapExternalObject,
    ) {
        allocator_traits_728c::construct_afc3(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_7390(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_ExternalString) {
        allocator_traits_728c::construct_97ed(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_60e6(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_JSObject) {
        allocator_traits_728c::construct_f0f1(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn construct_d006(alloc_: *mut ZoneAllocator_V_None_, slot: *mut V_None_, args: V_None_) {
        allocator_traits_ZoneAllocator_V_None_::construct_V_None__V_None__ref_0(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn construct_7455(
        alloc_: *mut internal_ZoneAllocator_BasicBlock_ptr_34ff7,
        slot: *mut *mut BasicBlock,
        args: *mut BasicBlock,
    ) {
        allocator_traits_ZoneAllocator_BasicBlock_ptr::construct_BasicBlock_ptr_03e5(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn construct_cc75(
        alloc_: *mut ZoneAllocator_DeoptFrame_ptr,
        slot: *mut *mut DeoptFrame,
        args: *mut DeoptFrame,
    ) {
        allocator_traits_ZoneAllocator_DeoptFrame_ptr::construct_DeoptFrame_ptr_1540(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn construct_4334(alloc_: *mut ZoneAllocator_Phi_ptr, slot: *mut *mut Phi, args: *mut Phi) {
        allocator_traits_ZoneAllocator_Phi_ptr::construct_Phi_ptr_Phi_ptr_ref_0(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn construct_08da(alloc_: *mut ZoneAllocator_ValueNode_ptr, slot: *mut *mut ValueNode, args: *mut Phi) {
        allocator_traits_ZoneAllocator_ValueNode_ptr::construct_ValueNode_ptr_Phi_ptr_ref_0(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_aa95(
        alloc_: *mut ZoneAllocator_ValueNode_ptr,
        slot: *mut *mut ValueNode,
        args: *mut ValueNode,
    ) {
        allocator_traits_ZoneAllocator_ValueNode_ptr::construct_ValueNode_ptr_ValueNode_ptr_0(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_8363(
        alloc_: *mut ZoneAllocator_ValueNode_ptr,
        slot: *mut *mut ValueNode,
        args: *mut ValueNode,
    ) {
        allocator_traits_ZoneAllocator_ValueNode_ptr::construct_ValueNode_ptr_afa3(alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_VirtualObject_ptr {
    #[inline]
    pub unsafe fn construct_3878(
        alloc_: *mut allocator_VirtualObject_ptr,
        slot: *mut *mut VirtualObject,
        args: *mut VirtualObject,
    ) {
        allocator_traits_allocator_VirtualObject_ptr::construct_7929(*alloc_, slot, args);
    }
}

impl FlatHashSetPolicy_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *const HeapObjectHeader) -> *mut *const HeapObjectHeader { slot }
}

impl FlatHashSetPolicy_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *const AstRawString) -> *mut *const AstRawString { slot }
}

impl FlatHashSetPolicy_const_PackNode_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *const PackNode) -> *mut *const PackNode { slot }
}

impl FlatHashSetPolicy_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut HeapObjectHeader) -> *mut *mut HeapObjectHeader { slot }
}

impl FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut i32) -> *mut i32 { slot }
}

impl FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn element(slot: *mut u32) -> *mut u32 { slot }
}

impl FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut Isolate) -> *mut *mut Isolate { slot }
}

impl FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut NormalPage) -> *mut *mut NormalPage { slot }
}

impl FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn element(slot: *mut Tagged_String_) -> *mut Tagged_String_ { slot }
}

impl FlatHashSetPolicy_f50e {
    #[inline]
    pub unsafe fn element(slot: *mut Tagged_ea67) -> *mut Tagged_ea67 { slot }
}

impl FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn element(slot: *mut V_None_) -> *mut V_None_ { slot }
}

impl FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut BasicBlock) -> *mut *mut BasicBlock { slot }
}

impl FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut DeoptFrame) -> *mut *mut DeoptFrame { slot }
}

impl FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut Phi) -> *mut *mut Phi { slot }
}

impl FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut ValueNode) -> *mut *mut ValueNode { slot }
}

impl FlatHashSetPolicy_VirtualObject_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut *mut VirtualObject) -> *mut *mut VirtualObject { slot }
}

impl FlatHashSetPolicy_const_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn apply_8ab8(
        f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq,
        args: *mut *const HeapObjectHeader,
    ) -> bool {
        DecomposeValue_7f49(f, args)
    }

    #[inline]
    pub unsafe fn apply_0efc(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
        args: *mut *const HeapObjectHeader,
    ) -> bool {
        DecomposeValue_008e(f, args)
    }

    #[inline]
    pub unsafe fn apply_4f0c(
        f: *mut container_internal_HashElement_Hash_1_0_baffa,
        args: *mut *const HeapObjectHeader,
    ) -> usize {
        DecomposeValue_3144(f, args)
    }

    #[inline]
    pub unsafe fn apply_2745(
        f: *mut raw_hash_set_8795_EmplaceDecomposable,
        args: *mut *const HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_f9c16 {
        DecomposeValue_ea72(f, args)
    }

    #[inline]
    pub unsafe fn apply_476e(
        f: *mut raw_hash_set_8795_EmplaceDecomposable,
        args: *const *mut HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_f9c16 {
        DecomposeValue_59b3(f, args)
    }
}

impl FlatHashSetPolicy_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn apply_104a(f: *mut EqualElement_const_AstRawString_ptr_Eq, args: *mut *const AstRawString) -> bool {
        DecomposeValue_ca52(f, args)
    }

    #[inline]
    pub unsafe fn apply_c00d(
        f: *mut container_internal_HashElement_Hash_1_0_457fd,
        args: *mut *const AstRawString,
    ) -> usize {
        DecomposeValue_396b(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e96(
        f: *mut raw_hash_set_e1cd_EmplaceDecomposable,
        args: *mut *const AstRawString,
    ) -> __Cr_pair_iterator_bool_a4678 {
        DecomposeValue_6be3(f, args)
    }
}

impl FlatHashSetPolicy_const_PackNode_ptr {
    #[inline]
    pub unsafe fn apply_a253(f: *mut EqualElement_const_PackNode_ptr_Eq, args: *mut *const PackNode) -> bool {
        DecomposeValue_25ff(f, args)
    }

    #[inline]
    pub unsafe fn apply_59ae(
        f: *mut container_internal_HashElement_Hash_1_0_b9468,
        args: *mut *const PackNode,
    ) -> usize {
        DecomposeValue_fb9f(f, args)
    }

    #[inline]
    pub unsafe fn apply_6a4c(
        f: *mut raw_hash_set_2503_EmplaceDecomposable,
        args: *mut *const PackNode,
    ) -> __Cr_pair_iterator_bool_b7317 {
        DecomposeValue_4cd5(f, args)
    }
}

impl FlatHashSetPolicy_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn apply_13b4(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93a09,
        args: *mut *mut HeapObjectHeader,
    ) -> bool {
        DecomposeValue_0de5(f, args)
    }

    #[inline]
    pub unsafe fn apply_3cab(
        f: *mut container_internal_HashElement_Hash_1_0_f71ed,
        args: *mut *mut HeapObjectHeader,
    ) -> usize {
        DecomposeValue_3c63(f, args)
    }

    #[inline]
    pub unsafe fn apply_d7b1(
        f: *mut raw_hash_set_b627_EmplaceDecomposable,
        args: *mut *mut HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_2be56 {
        DecomposeValue_7e5b(f, args)
    }
}

impl FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn apply_b44d(f: *mut EqualElement_i32_equal_to_i32, args: *mut i32) -> bool {
        DecomposeValue_252e(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_i32_1_0_i32_ref(f: *mut HashElement_Hash_i32_1_0, args: *mut i32) -> usize {
        DecomposeValue_HashElement_Hash_i32_1_0_i32_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_i32(
        f: *mut raw_hash_set_FlatHashSetPolicy_i32_EmplaceDecomposable,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_803b8 {
        DecomposeValue_EmplaceDecomposable_i32(f, args)
    }

    #[inline]
    pub unsafe fn apply_InsertSlot_0_i32_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_803b8 {
        DecomposeValue_InsertSlot_0_i32_ref(f, args)
    }
}

impl FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn apply_a58d(f: *mut EqualElement_u32_equal_to_u32, args: *mut u32) -> bool {
        DecomposeValue_4463(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_u32_1_0_u32_ref(f: *mut HashElement_Hash_u32_1_0, args: *mut u32) -> usize {
        DecomposeValue_HashElement_Hash_u32_1_0_u32_ref(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_bda89(
        f: *mut raw_hash_set_1128_EmplaceDecomposable,
        args: *mut u32,
    ) -> __Cr_pair_iterator_bool_a01dd {
        DecomposeValue_EmplaceDecomposable_u32(f, args)
    }
}

impl FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn apply_1378(f: *mut EqualElement_Isolate_ptr_Eq, args: *mut *mut Isolate) -> bool {
        DecomposeValue_12ba(f, args)
    }

    #[inline]
    pub unsafe fn apply_4557(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, args: *mut *mut Isolate) -> usize {
        DecomposeValue_202e(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Isolate_ptr(
        f: *mut raw_hash_set_FlatHashSetPolicy_Isolate_ptr_EmplaceDecomposable,
        args: *mut *mut Isolate,
    ) -> __Cr_pair_iterator_bool_3e157 {
        DecomposeValue_EmplaceDecomposable_Isolate_ptr(f, args)
    }
}

impl FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn apply_0bf5(f: *mut EqualElement_NormalPage_ptr_Eq, args: *mut *mut NormalPage) -> bool {
        DecomposeValue_c38e(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c27(
        f: *mut container_internal_HashElement_Hash_1_0_9424b,
        args: *mut *mut NormalPage,
    ) -> usize {
        DecomposeValue_04f6(f, args)
    }

    #[inline]
    pub unsafe fn apply_059b(
        f: *mut raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_EmplaceDecomposable,
        args: *mut *mut NormalPage,
    ) -> __Cr_pair_iterator_bool_9ee59 {
        DecomposeValue_224d(f, args)
    }
}

impl FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn apply_d95d(f: EqualElement_Tagged_String__KeyEqualSafe, args: *mut Tagged_String_) -> bool {
        DecomposeValue_6c5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_2529(f: HashElement_Hasher_0_8, args: *mut Tagged_String_) -> usize {
        DecomposeValue_d2bc(f, args)
    }

    #[inline]
    pub unsafe fn apply_eecf(
        f: *mut raw_hash_set_2ab8_EmplaceDecomposable,
        args: *mut Tagged_String_,
    ) -> __Cr_pair_iterator_bool_38c01 {
        DecomposeValue_16e2(f, args)
    }
}

impl FlatHashSetPolicy_f50e {
    #[inline]
    pub unsafe fn apply_7b3c(f: EqualElement_cf3e, args: *mut Tagged_ea67) -> bool { DecomposeValue_9083(f, args) }

    #[inline]
    pub unsafe fn apply_6fde(f: EqualElement_8a38, args: *mut Tagged_ea67) -> bool { DecomposeValue_fbf0(f, args) }

    #[inline]
    pub unsafe fn apply_2622(f: EqualElement_d6a8, args: *mut Tagged_ea67) -> bool { DecomposeValue_67c8(f, args) }

    #[inline]
    pub unsafe fn apply_0955(f: EqualElement_Tagged_JSObject_KeyEqualSafe, args: *mut Tagged_ea67) -> bool {
        DecomposeValue_e139(f, args)
    }

    #[inline]
    pub unsafe fn apply_7cf8(f: HashElement_Hasher_0_8, args: *mut Tagged_ea67) -> usize {
        DecomposeValue_6b10(f, args)
    }

    #[inline]
    pub unsafe fn apply_f451(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const Tagged_CppGCManagedBase,
    ) -> __Cr_pair_iterator_bool_9b51b {
        DecomposeValue_c0cc(f, args)
    }

    #[inline]
    pub unsafe fn apply_687c(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const Tagged_CppHeapExternalObject,
    ) -> __Cr_pair_iterator_bool_9b51b {
        DecomposeValue_b31e(f, args)
    }

    #[inline]
    pub unsafe fn apply_cc66(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const Tagged_ExternalString,
    ) -> __Cr_pair_iterator_bool_9b51b {
        DecomposeValue_43c6(f, args)
    }

    #[inline]
    pub unsafe fn apply_5ec2(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const Tagged_JSObject,
    ) -> __Cr_pair_iterator_bool_9b51b {
        DecomposeValue_2322(f, args)
    }
}

impl FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn apply_aca6(f: *mut EqualElement_V_None__equal_to_V_None_, args: *mut V_None_) -> bool {
        DecomposeValue_6f28(f, args)
    }

    #[inline]
    pub unsafe fn apply_d3b8(f: *mut HashElement_Hash_V_None__1_0, args: *mut V_None_) -> usize {
        DecomposeValue_7363(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_V_None__ref(
        f: *mut raw_hash_set_3a4d_EmplaceDecomposable,
        args: *const V_None_,
    ) -> __Cr_pair_iterator_bool_5d312 {
        DecomposeValue_EmplaceDecomposable_V_None__ref(f, args)
    }
}

impl FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn apply_136e(f: *mut EqualElement_BasicBlock_ptr_Eq, args: *mut *mut BasicBlock) -> bool {
        DecomposeValue_13c1(f, args)
    }

    #[inline]
    pub unsafe fn apply_75a2(
        f: *mut container_internal_HashElement_Hash_1_0_a3f6a,
        args: *mut *mut BasicBlock,
    ) -> usize {
        DecomposeValue_9e51(f, args)
    }

    #[inline]
    pub unsafe fn apply_de9e(
        f: *mut raw_hash_set_4215_EmplaceDecomposable,
        args: *const *mut BasicBlock,
    ) -> __Cr_pair_iterator_bool_460a8 {
        DecomposeValue_2406(f, args)
    }
}

impl FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn apply_ae84(f: *mut EqualElement_DeoptFrame_ptr_Eq, args: *mut *mut DeoptFrame) -> bool {
        DecomposeValue_c2ae(f, args)
    }

    #[inline]
    pub unsafe fn apply_29d5(
        f: *mut container_internal_HashElement_Hash_1_0_952bd,
        args: *mut *mut DeoptFrame,
    ) -> usize {
        DecomposeValue_286c(f, args)
    }

    #[inline]
    pub unsafe fn apply_0e6e(
        f: *mut raw_hash_set_4141_EmplaceDecomposable,
        args: *const *mut DeoptFrame,
    ) -> __Cr_pair_iterator_bool_6f620 {
        DecomposeValue_e18c(f, args)
    }
}

impl FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn apply_f2d0(f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36, args: *mut *mut Phi) -> bool {
        DecomposeValue_03ad(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_1_0_Phi_ptr_ref(
        f: *mut container_internal_HashElement_Hash_1_0_07abe,
        args: *mut *mut Phi,
    ) -> usize {
        DecomposeValue_HashElement_Hash_1_0_Phi_ptr_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Phi_ptr_ref(
        f: *mut raw_hash_set_7646_EmplaceDecomposable,
        args: *const *mut Phi,
    ) -> __Cr_pair_iterator_bool_5332e {
        container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_9a7a3(
            f, args,
        )
    }
}

impl FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn apply_38cb(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_96889,
        args: *mut *mut ValueNode,
    ) -> bool {
        DecomposeValue_c41d(f, args)
    }

    #[inline]
    pub unsafe fn apply_9ead(f: *mut EqualElement_ValueNode_ptr_Eq, args: *mut *mut ValueNode) -> bool {
        DecomposeValue_4f96(f, args)
    }

    #[inline]
    pub unsafe fn apply_9489(
        f: *mut container_internal_HashElement_Hash_1_0_241d2,
        args: *mut *mut ValueNode,
    ) -> usize {
        DecomposeValue_a8ef(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Phi_ptr_ref(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *const *mut Phi,
    ) -> __Cr_pair_iterator_bool_6c164 {
        container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_011a2(
            f, args,
        )
    }

    #[inline]
    pub unsafe fn apply_6f99(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *mut *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_6c164 {
        DecomposeValue_e4a9(f, args)
    }

    #[inline]
    pub unsafe fn apply_24cf(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_6c164 {
        DecomposeValue_dc56(f, args)
    }
}

impl FlatHashSetPolicy_VirtualObject_ptr {
    #[inline]
    pub unsafe fn apply_6f7b(
        f: *mut container_internal_EqualElement_VirtualObject_ptr_Eq_9908f,
        args: *mut *mut VirtualObject,
    ) -> bool {
        DecomposeValue_a93d(f, args)
    }

    #[inline]
    pub unsafe fn apply_0c3f(
        f: *mut container_internal_HashElement_Hash_1_0_fbe20,
        args: *mut *mut VirtualObject,
    ) -> usize {
        DecomposeValue_b3c5(f, args)
    }

    #[inline]
    pub unsafe fn apply_108b(
        f: *mut raw_hash_set_8a44_EmplaceDecomposable,
        args: *mut *mut VirtualObject,
    ) -> __Cr_pair_iterator_bool_8f7e4 {
        DecomposeValue_b64c(f, args)
    }
}
