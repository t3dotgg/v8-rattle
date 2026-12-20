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

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_728c};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::compiler::turboshaft::index::{None_, V};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_16e2, DecomposeValue_224d, DecomposeValue_2322, DecomposeValue_2406, DecomposeValue_252e,
    DecomposeValue_43c6, DecomposeValue_4463, DecomposeValue_4cd5, DecomposeValue_59b3, DecomposeValue_6b10,
    DecomposeValue_6be3, DecomposeValue_6c5e, DecomposeValue_6f28, DecomposeValue_7363, DecomposeValue_7e5b,
    DecomposeValue_EmplaceDecomposable_Isolate_ptr, DecomposeValue_EmplaceDecomposable_V_None__ref,
    DecomposeValue_EmplaceDecomposable_i32, DecomposeValue_EmplaceDecomposable_u32,
    DecomposeValue_HashElement_Hash_i32_1_0_i32_ref, DecomposeValue_HashElement_Hash_u32_1_0_u32_ref,
    DecomposeValue_InsertSlot_0_i32_ref, DecomposeValue_b31e, DecomposeValue_b64c, DecomposeValue_c0cc,
    DecomposeValue_d2bc, DecomposeValue_dc56, DecomposeValue_e18c, DecomposeValue_e4a9, DecomposeValue_ea72,
    container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_011a2,
    container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_9a7a3,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EraseIf_9699, raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_base::HeapBase_FilterSampledObjects_Lambda;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, Phi, ValueNode, VirtualObject};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
use crate::src::objects::string::{ExternalString, String_};
use crate::src::objects::tagged::{internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposeValue_Tagged_ea67_ref, EqualElement, EqualElement_Tagged_String__KeyEqualSafe,
    EqualElement_V_None__equal_to_V_None_, EqualElement_i32_equal_to_i32, EqualElement_u32_equal_to_u32, HashElement,
    HashElement_Hash_V_None__1_0, HashElement_Hash_i32_1_0, HashElement_Hash_u32_1_0, HashElement_Hasher_0_8,
    IsDestructionTrivial, container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_23439,
    container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_6193d,
    container_internal_DecomposeValue_T_T_314_15d1d, container_internal_DecomposeValue_T_T_314_67127,
    container_internal_DecomposeValue_T_T_314_a3915,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, container_internal_raw_hash_set_61e2b,
    container_internal_raw_hash_set_7fdff, container_internal_raw_hash_set_EmplaceDecomposable_fa565,
    raw_hash_set_1128, raw_hash_set_1128_EmplaceDecomposable, raw_hash_set_1128_iterator, raw_hash_set_2503_iterator,
    raw_hash_set_2ab8, raw_hash_set_2ab8_EmplaceDecomposable, raw_hash_set_2ab8_iterator, raw_hash_set_3a4d,
    raw_hash_set_3a4d_EmplaceDecomposable, raw_hash_set_3a4d_iterator, raw_hash_set_4141,
    raw_hash_set_4141_EmplaceDecomposable, raw_hash_set_4141_iterator, raw_hash_set_4215,
    raw_hash_set_4215_EmplaceDecomposable, raw_hash_set_4215_iterator, raw_hash_set_7646,
    raw_hash_set_7646_EmplaceDecomposable, raw_hash_set_7646_iterator, raw_hash_set_80a2,
    raw_hash_set_80a2_EmplaceDecomposable, raw_hash_set_80a2_iterator, raw_hash_set_8795_iterator,
    raw_hash_set_8a44_iterator, raw_hash_set_9600, raw_hash_set_9600_EmplaceDecomposable, raw_hash_set_9600_iterator,
    raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator, raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_i32_iterator, raw_hash_set_b627_iterator, raw_hash_set_e1cd_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "unittests")]
use crate::lib::__functional::operations::equal_to_DictionaryEntry_string;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::allocator_DictionaryEntry_string;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    container_internal_DecomposeValue_T_T_314_7c405, container_internal_DecomposeValue_T_T_314_e38c7,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_3b56, raw_hash_set_939e, raw_hash_set_9456, raw_hash_set_FlatHashSetPolicy_string, raw_hash_set_dc7d,
    raw_hash_set_ea0c,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_DictionaryEntry_string;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_StateEqual, DFA_StateHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterTree_PrefilterEqual, PrefilterTree_PrefilterHash};

/// -----------------------------------------------------------------------------
/// absl::flat_hash_set
/// -----------------------------------------------------------------------------
///
/// An `absl::flat_hash_set<T>` is an unordered associative container which has
/// been optimized for both speed and memory footprint in most common use cases.
/// Its interface is similar to that of `std::unordered_set<T>` with the
/// following notable differences:
///
/// * Requires keys that are MoveConstructible
/// * Supports heterogeneous lookup, through `find()` and `insert()`, provided
///   that the set is provided a compatible heterogeneous hashing function and
///   equality operator. See below for details.
/// * Invalidates any references and pointers to elements within the table after
///   `rehash()` and when the table is moved.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash set.
/// * Returns `void` from the `erase(iterator)` overload.
/// * Constructors accept reservation size as an optional argument instead of
///   bucket count. Reservation size is the number of elements that fits in the
///   set before rehash.
/// * insert/emplace and other modification functions return special iterator
///   that doesn't support iteration. std::next(it) for such iterators would
///   always point to the end().
///
/// By default, `flat_hash_set` uses the `absl::Hash` hashing framework. All
/// fundamental and Abseil types that support the `absl::Hash` framework have a
/// compatible equality operator for comparing insertions into `flat_hash_set`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::flat_hash_set` at interface boundaries in dynamically loaded
/// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
/// be randomized across dynamically loaded libraries.
///
/// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
/// parameters can be used or `T` should have public inner types
/// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
/// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
/// well-formed. Both types are basically functors:
/// * `Hash` should support `size_t operator()(U val) const` that returns a hash
/// for the given `val`.
/// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
/// if `lhs` is equal to `rhs`.
///
/// In most cases `T` needs only to provide the `absl_container_hash`. In this
/// case `std::equal_to<void>` will be used instead of `eq` part.
///
/// NOTE: A `flat_hash_set` stores its keys directly inside its implementation
/// array to avoid memory indirection. Because a `flat_hash_set` is designed to
/// move data when rehashed, set keys will not retain pointer stability. If you
/// require pointer stability, consider using
/// `absl::flat_hash_set<std::unique_ptr<T>>`. If your type is not moveable and
/// you require pointer stability, consider `absl::node_hash_set` instead.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a flat hash set of three strings
///   absl::flat_hash_set<std::string> ducks =
///     {"huey", "dewey", "louie"};
///
///   // Insert a new element into the flat hash set
///   ducks.insert("donald");
///
///   // Force a rehash of the flat hash set
///   ducks.rehash(0);
///
///   // See if "dewey" is present
///   if (ducks.contains("dewey")) {
///     std::cout << "We found dewey!" << std::endl;
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_set<T, Hash, Eq, Allocator, U> {
    pub base: U,
    pub _of: std::marker::PhantomData<(T, Hash, Eq, Allocator)>,
}

pub type flat_hash_set_d04b = flat_hash_set<
    *const HeapObjectHeader,
    HashEq_Hash<*const HeapObjectHeader>,
    HashEq_Eq<*const HeapObjectHeader>,
    allocator<*const HeapObjectHeader>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const HeapObjectHeader>>,
>;

impl<T: Copy>
    flat_hash_set<
        T,
        HashEq_Hash<T>,
        HashEq_Eq<T>,
        allocator<T>,
        container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>,
    >
{
    #[inline]
    pub unsafe fn absl_dtor_9d6e1(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<T>>::container_internal_dtor_366d5(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>,
        );
    }
}

#[cfg(feature = "redline")]
pub type flat_hash_set_cc20 = flat_hash_set<
    *const Binding,
    HashEq_Hash<*const Binding>,
    HashEq_Eq<*const Binding>,
    allocator<*const Binding>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Binding>>,
>;

#[cfg(feature = "redline")]
pub type flat_hash_set_const_Node_ptr_d57b = flat_hash_set<
    *const Node,
    HashEq_Hash<*const Node>,
    HashEq_Eq<*const Node>,
    allocator<*const Node>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>>,
>;

pub type flat_hash_set_edcb = flat_hash_set<
    *const AstRawString,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    allocator<*const AstRawString>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const AstRawString>>,
>;

pub type flat_hash_set_d6c5 = flat_hash_set<
    *const PackNode,
    HashEq_Hash<*const PackNode>,
    HashEq_Eq<*const PackNode>,
    allocator<*const PackNode>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const PackNode>>,
>;

impl rt::Destroy for flat_hash_set_d6c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_d6c5) { flat_hash_set_d6c5::absl_dtor_9d6e1(this) }
}

pub type flat_hash_set_c5c4 = flat_hash_set<
    *mut HeapObjectHeader,
    HashEq_Hash<*mut HeapObjectHeader>,
    HashEq_Eq<*mut HeapObjectHeader>,
    allocator<*mut HeapObjectHeader>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut HeapObjectHeader>>,
>;

impl rt::Destroy for flat_hash_set_c5c4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_c5c4) { flat_hash_set_c5c4::absl_dtor_9d6e1(this) }
}

impl<T: Copy, Hash: Copy, Eq: Copy>
    flat_hash_set<T, Hash, Eq, allocator<T>, container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>>
{
    #[inline]
    pub unsafe fn absl_new_T_46921(p1: *mut Self) -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashSetPolicy<T>>::container_internal_new_T_35851::<
                Hash,
                Eq,
            >(p1 as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>),
            _of: std::marker::PhantomData,
        }
    }

    /// Constructors and Assignment Operators
    ///
    /// A flat_hash_set supports the same overload set as `std::unordered_set`
    /// for construction and assignment:
    ///
    /// *  Default constructor
    ///
    ///    // No allocation for the table's elements is made.
    ///    absl::flat_hash_set<std::string> set1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::flat_hash_set<std::string> set2 =
    ///       {{"huey"}, {"dewey"}, {"louie"},};
    ///
    /// * Copy constructor
    ///
    ///   absl::flat_hash_set<std::string> set3(set2);
    ///
    /// * Copy assignment operator
    ///
    ///   // Hash functor and Comparator are copied as well
    ///   absl::flat_hash_set<std::string> set4;
    ///   set4 = set3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::flat_hash_set<std::string> set5(std::move(set4));
    ///
    ///   // After the move, set4 is in a valid but unspecified state. The only
    ///   // operations guaranteed to be safe on a moved-from set are destruction,
    ///   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    ///   // iteration) results in undefined behavior.
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::flat_hash_set<std::string> set6;
    ///   set6 = std::move(set5);
    ///
    ///   // Same moved-from guarantees apply to set5 after this operation.
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::string> v = {"a", "b"};
    ///   absl::flat_hash_set<std::string> set7(v.begin(), v.end());
    ///
    /// * from_range constructor (C++23)
    ///
    ///   std::vector<std::string> v = {"a", "b"};
    ///   absl::flat_hash_set<std::string> set8(std::from_range, v);
    #[inline]
    pub unsafe fn absl_new_5aaa5() -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashSetPolicy<T>>::container_internal_new_ce5b9(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn absl_new_4ccbb() -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashSetPolicy<T>>::container_internal_new_24cad(),
            _of: std::marker::PhantomData,
        }
    }
}

impl flat_hash_set_c5c4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::op_assign_raw_hash_set_b627_ref(this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut HeapObjectHeader>>, p1 as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut HeapObjectHeader>>);
        this
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_set_1d07 = flat_hash_set<
    DictionaryEntry<basic_string<i8>>,
    Hash_DictionaryEntry_string,
    equal_to_DictionaryEntry_string,
    allocator_DictionaryEntry_string,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy_DictionaryEntry_string>,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_set_a819 = flat_hash_set<
    DictionaryEntry<vector_i32>,
    Hash<DictionaryEntry<vector_i32>>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_i32>>,
    allocator<DictionaryEntry<vector_i32>>,
    raw_hash_set_9456,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_set_d0ad = flat_hash_set<
    DictionaryEntry<vector_JsType>,
    Hash<DictionaryEntry<vector_JsType>>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_JsType>>,
    allocator<DictionaryEntry<vector_JsType>>,
    raw_hash_set_939e,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_set_c918 = flat_hash_set<
    DictionaryEntry<vector_u16>,
    Hash<DictionaryEntry<vector_u16>>,
    __Cr_equal_to_7c429<DictionaryEntry<vector_u16>>,
    allocator<DictionaryEntry<vector_u16>>,
    raw_hash_set_ea0c,
>;

pub type flat_hash_set_i32_Hash_i32_e113 = flat_hash_set<
    i32,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator<i32>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
>;

impl rt::Destroy for flat_hash_set_i32_Hash_i32_e113 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_i32_Hash_i32_e113) {
        flat_hash_set_i32_Hash_i32_e113::absl_dtor_e4b5b(this)
    }
}

impl flat_hash_set_i32_Hash_i32_e113 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::ctor(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            p1 as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
        );
    }
}

impl<T: Copy>
    flat_hash_set<
        T,
        Hash<T>,
        __Cr_equal_to_7c429<T>,
        allocator<T>,
        container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>,
    >
{
    #[inline]
    pub unsafe fn absl_dtor_e4b5b(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<T>>::container_internal_dtor_08121(
            this as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<T>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_set_State_ptr_5084 =
    flat_hash_set<*mut DFA_State, DFA_StateHash, DFA_StateEqual, allocator<*mut DFA_State>, raw_hash_set_3b56>;

impl<T: Copy, Hash: Copy, Eq: Copy>
    flat_hash_set<T, Hash, Eq, allocator<T>, container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<T>, Hash, Eq>>
{
    #[inline]
    pub unsafe fn absl_dtor_ee225(this: *mut Self) {
        container_internal_raw_hash_set_7fdff::<FlatHashSetPolicy<T>, Hash, Eq>::container_internal_dtor_59397(
            this as *mut container_internal_raw_hash_set_7fdff<FlatHashSetPolicy<T>, Hash, Eq>,
        );
    }

    #[inline]
    pub unsafe fn absl_new_510c9() -> Self {
        Self {
            base: container_internal_raw_hash_set_7fdff::<FlatHashSetPolicy<T>, Hash, Eq>::container_internal_new_9fc2b(
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_set_Prefilter_ptr_6b8e = flat_hash_set<
    *mut Prefilter,
    PrefilterTree_PrefilterHash,
    PrefilterTree_PrefilterEqual,
    allocator<*mut Prefilter>,
    raw_hash_set_dc7d,
>;

#[cfg(feature = "redline")]
pub type flat_hash_set_Binding_ptr_Hash_6e52 = flat_hash_set<
    *mut Binding,
    HashEq_Hash<*mut Binding>,
    HashEq_Eq<*mut Binding>,
    allocator<*mut Binding>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>>,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_set_string_46e1 = flat_hash_set<
    basic_string<i8>,
    StringHash,
    StringEq,
    allocator<basic_string<i8>>,
    raw_hash_set_FlatHashSetPolicy_string,
>;

pub type flat_hash_set_string_view_8258 = flat_hash_set<
    basic_string_view<i8, char_traits_i8>,
    StringHash,
    StringEq,
    allocator_string_view,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
>;

pub type flat_hash_set_u8_Hash_u8_e5c9 = flat_hash_set<
    u8,
    Hash<u8>,
    __Cr_equal_to_7c429<u8>,
    allocator<u8>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<u8>>,
>;

pub type flat_hash_set_u32_Hash_u32_99f8 = flat_hash_set<
    u32,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    allocator<u32>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<u32>>,
>;

pub type flat_hash_set_u32_Hash_u32_bae3 =
    flat_hash_set<u32, Hash<u32>, __Cr_equal_to_7c429<u32>, ZoneAllocator<u32>, raw_hash_set_1128>;

impl flat_hash_set_u32_Hash_u32_bae3 {
    #[inline]
    pub unsafe fn ctor_usize_Hash_u32_ref_equal_to_u32_ref_ZoneAllocat(
        this: *mut Self,
        p1: usize,
        p2: Hash<u32>,
        p3: __Cr_equal_to_7c429<u32>,
        p4: ZoneAllocator<u32>,
    ) {
        raw_hash_set_1128::container_internal_ctor_usize_Hash_u32_ref_equal_to_u32_ref_ZoneAllocat_249b8(
            this as *mut raw_hash_set_1128,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

pub type flat_hash_set_u16_Hash_u16_5a9f = flat_hash_set<
    u16,
    Hash<u16>,
    __Cr_equal_to_7c429<u16>,
    allocator<u16>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<u16>>,
>;

pub type flat_hash_set_Isolate_ptr_Hash_fdf1 = flat_hash_set<
    *mut Isolate,
    HashEq_Hash<*mut Isolate>,
    HashEq_Eq<*mut Isolate>,
    allocator<*mut Isolate>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Isolate>>,
>;

pub type flat_hash_set_NormalPage_ptr_31cc = flat_hash_set<
    *mut NormalPage,
    HashEq_Hash<*mut NormalPage>,
    HashEq_Eq<*mut NormalPage>,
    allocator<*mut NormalPage>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut NormalPage>>,
>;

pub type flat_hash_set_Tagged_String__fe0a = flat_hash_set<
    internal_Tagged_c3d49<String_>,
    Object_Hasher,
    Object_KeyEqualSafe,
    allocator<internal_Tagged_c3d49<String_>>,
    raw_hash_set_2ab8,
>;

pub type flat_hash_set_3723 = flat_hash_set<
    internal_Tagged_351e1<Union_JSObject_bc8a>,
    Object_Hasher,
    Object_KeyEqualSafe,
    allocator<internal_Tagged_351e1<Union_JSObject_bc8a>>,
    raw_hash_set_9600,
>;

impl rt::Destroy for flat_hash_set_3723 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_3723) { flat_hash_set_3723::absl_dtor_ee225(this) }
}

impl flat_hash_set_3723 {
    #[inline]
    pub unsafe fn new_flat_hash_set_3723_ref(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set_9600::new_raw_hash_set_9600_ref(p1 as *mut raw_hash_set_9600),
            _of: std::marker::PhantomData,
        }
    }
}

pub type flat_hash_set_V_None__bd4c =
    flat_hash_set<V<None_>, Hash<V<None_>>, __Cr_equal_to_7c429<V<None_>>, ZoneAllocator<V<None_>>, raw_hash_set_3a4d>;

impl flat_hash_set_V_None__bd4c {
    #[inline]
    pub unsafe fn ctor_usize_Hash_V_None__ref_equal_to_V_None__ref_Zon(
        this: *mut Self,
        p1: usize,
        p2: Hash<V<None_>>,
        p3: __Cr_equal_to_7c429<V<None_>>,
        p4: ZoneAllocator<V<None_>>,
    ) {
        raw_hash_set_3a4d::ctor_usize_Hash_V_None__ref_equal_to_V_None__ref_Zon(
            this as *mut raw_hash_set_3a4d,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_c3aa2(this: *mut Self) {
        raw_hash_set_3a4d::container_internal_dtor_a6e81(this as *mut raw_hash_set_3a4d);
    }
}

pub type flat_hash_set_BasicBlock_ptr_bb95 = flat_hash_set<
    *mut BasicBlock,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    raw_hash_set_4215,
>;

impl<T: Copy>
    flat_hash_set<
        *mut T,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<*mut T>,
        container_internal_raw_hash_set_61e2b<
            FlatHashSetPolicy<*mut T>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<*mut T>,
        >,
    >
{
    #[inline]
    pub unsafe fn absl_new_T_61619(p1: *mut Self) -> Self {
        Self {
            base: container_internal_raw_hash_set_61e2b::<
                FlatHashSetPolicy<*mut T>,
                HashEq_Hash<*mut T>,
                HashEq_Eq<*mut T>,
                ZoneAllocator<*mut T>,
            >::new::<*mut T>(
                p1 as *mut container_internal_raw_hash_set_61e2b<
                    FlatHashSetPolicy<*mut T>,
                    HashEq_Hash<*mut T>,
                    HashEq_Eq<*mut T>,
                    ZoneAllocator<*mut T>,
                >,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl flat_hash_set_BasicBlock_ptr_bb95 {
    #[inline]
    pub unsafe fn ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_BasicBlock_(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator<*mut BasicBlock>,
    ) {
        raw_hash_set_4215::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_BasicBlock_(
            this as *mut raw_hash_set_4215,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_c1ab2(this: *mut Self) {
        raw_hash_set_4215::container_internal_dtor_869cd(this as *mut raw_hash_set_4215);
    }
}

pub type flat_hash_set_DeoptFrame_ptr_3a4e = flat_hash_set<
    *mut DeoptFrame,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    raw_hash_set_4141,
>;

impl flat_hash_set_DeoptFrame_ptr_3a4e {
    #[inline]
    pub unsafe fn ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_DeoptFrame_(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut DeoptFrame>,
        p3: HashEq_Eq<*mut DeoptFrame>,
        p4: ZoneAllocator<*mut DeoptFrame>,
    ) {
        raw_hash_set_4141::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_DeoptFrame_(
            this as *mut raw_hash_set_4141,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

pub type flat_hash_set_Phi_ptr_Hash_Eq_c5dd =
    flat_hash_set<*mut Phi, HashEq_Hash<*mut Phi>, HashEq_Eq<*mut Phi>, ZoneAllocator<*mut Phi>, raw_hash_set_7646>;

impl flat_hash_set_Phi_ptr_Hash_Eq_c5dd {
    #[inline]
    pub unsafe fn ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_Phi_ptr_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Phi>,
        p3: HashEq_Eq<*mut Phi>,
        p4: ZoneAllocator<*mut Phi>,
    ) {
        raw_hash_set_7646::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_Phi_ptr_ref(
            this as *mut raw_hash_set_7646,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_c3f43(this: *mut Self) {
        raw_hash_set_7646::container_internal_dtor_b725b(this as *mut raw_hash_set_7646);
    }
}

pub type flat_hash_set_ValueNode_ptr_47b4 = flat_hash_set<
    *mut ValueNode,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    raw_hash_set_80a2,
>;

impl flat_hash_set_ValueNode_ptr_47b4 {
    #[inline]
    pub unsafe fn ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_ValueNode_p(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator<*mut ValueNode>,
    ) {
        raw_hash_set_80a2::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_ValueNode_p(
            this as *mut raw_hash_set_80a2,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_02d29(this: *mut Self) {
        raw_hash_set_80a2::container_internal_dtor_ad852(this as *mut raw_hash_set_80a2);
    }
}

pub type flat_hash_set_be8d = flat_hash_set<
    *mut VirtualObject,
    HashEq_Hash<*mut VirtualObject>,
    HashEq_Eq<*mut VirtualObject>,
    allocator<*mut VirtualObject>,
    container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut VirtualObject>>,
>;

impl rt::Destroy for flat_hash_set_be8d {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_set_be8d) { flat_hash_set_be8d::absl_dtor_9d6e1(this) }
}

/// erase_if(flat_hash_set<>, Pred)
///
/// Erases all elements that satisfy the predicate `pred` from the container `c`.
/// Returns the number of erased elements.
pub unsafe fn erase_if_e1f1(c: *mut flat_hash_set_c5c4, mut pred: HeapBase_FilterSampledObjects_Lambda) -> usize {
    EraseIf_9699(
        &raw mut pred,
        c as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut HeapObjectHeader>>,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicy_DictionaryEntry_string = FlatHashSetPolicy<DictionaryEntry<basic_string<i8>>>;

pub type FlatHashSetPolicy_string_view = FlatHashSetPolicy<basic_string_view<i8, char_traits_i8>>;

impl<T: Copy> FlatHashSetPolicy<T> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_568_5af8d(alloc_: *mut allocator<T>, slot: *mut T, args: T) {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_568_f86ab(alloc_: *mut ZoneAllocator<T>, slot: *mut T, args: T) {
        allocator_traits::<ZoneAllocator<T>>::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<T>, T>(
            alloc_, slot, args,
        );
    }

    #[inline]
    pub unsafe fn element(slot: *mut T) -> *mut T { slot }
}

impl<T: Copy> FlatHashSetPolicy<*const T> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_568_cb1b5(
        alloc_: *mut allocator<*const T>,
        slot: *mut *const T,
        args: *mut T,
    ) {
        allocator_traits::<allocator<*const T>>::__Cr_construct_T_T_T_361_66225(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_585_f772f(
        f: *mut EqualElement<*const T, HashEq_Eq<*const T>>,
        args: *mut *const T,
    ) -> bool {
        container_internal_DecomposeValue_T_T_314_a3915::<T>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_585_b734d(
        f: *mut EqualElement<*mut T, HashEq_Eq<*const T>>,
        args: *mut *const T,
    ) -> bool {
        container_internal_DecomposeValue_T_T_314_15d1d::<T>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_585_f4835(
        f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
        args: *mut *const T,
    ) -> usize {
        container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_23439::<T>(f, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_568_c1675(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_63c33(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_568_c6d2d(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_2ab55(*alloc_, slot, args);
    }

    /// Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> integral_constant<bool> {
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_destroy_T_T_372_6c20b(
            *alloc_, slot,
        );
        IsDestructionTrivial()
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_585_aeaf3(
        f: *mut EqualElement<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        container_internal_DecomposeValue_T_T_314_7c405::<T>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_585_ec747(
        f: *mut HashElement<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>,
        args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        container_internal_DecomposeValue_T_T_314_e38c7::<T>(f, args)
    }
}

impl FlatHashSetPolicy<internal_Tagged_351e1<Union_JSObject_bc8a>> {
    #[inline]
    pub unsafe fn construct_allocator_9bdd_ptr<T: Copy>(
        alloc_: *mut allocator<internal_Tagged_351e1<Union_JSObject_bc8a>>,
        slot: *mut internal_Tagged_351e1<Union_JSObject_bc8a>,
        args: internal_Tagged_c3d49<T>,
    ) {
        allocator_traits_728c::construct_allocator_9bdd_ref::<T>(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn apply_Tagged_ea67_ref<T: Copy>(
        f: EqualElement<internal_Tagged_c3d49<T>, Object_KeyEqualSafe>,
        args: *mut internal_Tagged_351e1<Union_JSObject_bc8a>,
    ) -> bool {
        DecomposeValue_Tagged_ea67_ref::<T>(f, args)
    }
}

impl FlatHashSetPolicy<*mut ValueNode> {
    #[inline]
    pub unsafe fn construct_08da(
        alloc_: *mut ZoneAllocator<*mut ValueNode>,
        slot: *mut *mut ValueNode,
        args: *mut Phi,
    ) {
        allocator_traits::<ZoneAllocator<*mut ValueNode>>::__Cr_construct_T_T_T_361_c8f6d::<
            *mut ZoneAllocator<*mut ValueNode>,
            ValueNode,
            Phi,
        >(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_apply_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_585_59bbd(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *const *mut Phi,
    ) -> pair<raw_hash_set_80a2_iterator, bool> {
        container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_011a2(
            f, args,
        )
    }

    #[inline]
    pub unsafe fn apply_6f99(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_80a2_iterator, bool> {
        DecomposeValue_e4a9(f, args)
    }

    #[inline]
    pub unsafe fn apply_24cf(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        args: *const *mut ValueNode,
    ) -> pair<raw_hash_set_80a2_iterator, bool> {
        DecomposeValue_dc56(f, args)
    }
}

impl FlatHashSetPolicy<*const HeapObjectHeader> {
    #[inline]
    pub unsafe fn apply_2745(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const HeapObjectHeader>>,
        args: *mut *const HeapObjectHeader,
    ) -> pair<raw_hash_set_8795_iterator, bool> {
        DecomposeValue_ea72(f, args)
    }

    #[inline]
    pub unsafe fn apply_476e(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const HeapObjectHeader>>,
        args: *const *mut HeapObjectHeader,
    ) -> pair<raw_hash_set_8795_iterator, bool> {
        DecomposeValue_59b3(f, args)
    }
}

impl FlatHashSetPolicy<*const AstRawString> {
    #[inline]
    pub unsafe fn apply_9e96(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const AstRawString>>,
        args: *mut *const AstRawString,
    ) -> pair<raw_hash_set_e1cd_iterator, bool> {
        DecomposeValue_6be3(f, args)
    }
}

impl FlatHashSetPolicy<*const PackNode> {
    #[inline]
    pub unsafe fn apply_6a4c(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*const PackNode>>,
        args: *mut *const PackNode,
    ) -> pair<raw_hash_set_2503_iterator, bool> {
        DecomposeValue_4cd5(f, args)
    }
}

impl<T: Copy> FlatHashSetPolicy<*mut T> {
    #[inline]
    pub unsafe fn container_internal_apply_T_T_585_5697b<U: Copy>(
        f: *mut EqualElement<*mut U, HashEq_Eq<*mut T>>,
        args: *mut *mut T,
    ) -> bool {
        container_internal_DecomposeValue_T_T_314_67127::<U, T>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_585_4ea85(
        f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
        args: *mut *mut T,
    ) -> usize {
        container_internal_DecomposeValue_HashElement_Hash_1_0_ref_T_314_6193d::<T>(f, args)
    }
}

impl FlatHashSetPolicy<*mut HeapObjectHeader> {
    #[inline]
    pub unsafe fn apply_d7b1(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut HeapObjectHeader>>,
        args: *mut *mut HeapObjectHeader,
    ) -> pair<raw_hash_set_b627_iterator, bool> {
        DecomposeValue_7e5b(f, args)
    }
}

impl FlatHashSetPolicy<i32> {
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
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<i32>>,
        args: *mut i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_i32_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_i32(f, args)
    }

    #[inline]
    pub unsafe fn apply_InsertSlot_0_i32_ref(
        f: *mut raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0,
        args: *mut i32,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_i32_iterator, bool> {
        DecomposeValue_InsertSlot_0_i32_ref(f, args)
    }
}

impl FlatHashSetPolicy<u32> {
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
    ) -> pair<raw_hash_set_1128_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_u32(f, args)
    }
}

impl FlatHashSetPolicy<*mut Isolate> {
    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_Isolate_ptr(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut Isolate>>,
        args: *mut *mut Isolate,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_Isolate_ptr(f, args)
    }
}

impl FlatHashSetPolicy<*mut NormalPage> {
    #[inline]
    pub unsafe fn apply_059b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut NormalPage>>,
        args: *mut *mut NormalPage,
    ) -> pair<raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator, bool> {
        DecomposeValue_224d(f, args)
    }
}

impl FlatHashSetPolicy<internal_Tagged_c3d49<String_>> {
    #[inline]
    pub unsafe fn apply_d95d(
        f: EqualElement_Tagged_String__KeyEqualSafe,
        args: *mut internal_Tagged_c3d49<String_>,
    ) -> bool {
        DecomposeValue_6c5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_2529(f: HashElement_Hasher_0_8, args: *mut internal_Tagged_c3d49<String_>) -> usize {
        DecomposeValue_d2bc(f, args)
    }

    #[inline]
    pub unsafe fn apply_eecf(
        f: *mut raw_hash_set_2ab8_EmplaceDecomposable,
        args: *mut internal_Tagged_c3d49<String_>,
    ) -> pair<raw_hash_set_2ab8_iterator, bool> {
        DecomposeValue_16e2(f, args)
    }
}

impl FlatHashSetPolicy<internal_Tagged_351e1<Union_JSObject_bc8a>> {
    #[inline]
    pub unsafe fn apply_7cf8(
        f: HashElement_Hasher_0_8,
        args: *mut internal_Tagged_351e1<Union_JSObject_bc8a>,
    ) -> usize {
        DecomposeValue_6b10(f, args)
    }

    #[inline]
    pub unsafe fn apply_f451(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const internal_Tagged_c3d49<CppGCManagedBase>,
    ) -> pair<raw_hash_set_9600_iterator, bool> {
        DecomposeValue_c0cc(f, args)
    }

    #[inline]
    pub unsafe fn apply_687c(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const internal_Tagged_c3d49<CppHeapExternalObject>,
    ) -> pair<raw_hash_set_9600_iterator, bool> {
        DecomposeValue_b31e(f, args)
    }

    #[inline]
    pub unsafe fn apply_cc66(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const internal_Tagged_c3d49<ExternalString>,
    ) -> pair<raw_hash_set_9600_iterator, bool> {
        DecomposeValue_43c6(f, args)
    }

    #[inline]
    pub unsafe fn apply_5ec2(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        args: *const internal_Tagged_c3d49<JSObject>,
    ) -> pair<raw_hash_set_9600_iterator, bool> {
        DecomposeValue_2322(f, args)
    }
}

impl FlatHashSetPolicy<V<None_>> {
    #[inline]
    pub unsafe fn apply_aca6(f: *mut EqualElement_V_None__equal_to_V_None_, args: *mut V<None_>) -> bool {
        DecomposeValue_6f28(f, args)
    }

    #[inline]
    pub unsafe fn apply_d3b8(f: *mut HashElement_Hash_V_None__1_0, args: *mut V<None_>) -> usize {
        DecomposeValue_7363(f, args)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_V_None__ref(
        f: *mut raw_hash_set_3a4d_EmplaceDecomposable,
        args: *const V<None_>,
    ) -> pair<raw_hash_set_3a4d_iterator, bool> {
        DecomposeValue_EmplaceDecomposable_V_None__ref(f, args)
    }
}

impl FlatHashSetPolicy<*mut BasicBlock> {
    #[inline]
    pub unsafe fn apply_de9e(
        f: *mut raw_hash_set_4215_EmplaceDecomposable,
        args: *const *mut BasicBlock,
    ) -> pair<raw_hash_set_4215_iterator, bool> {
        DecomposeValue_2406(f, args)
    }
}

impl FlatHashSetPolicy<*mut DeoptFrame> {
    #[inline]
    pub unsafe fn apply_0e6e(
        f: *mut raw_hash_set_4141_EmplaceDecomposable,
        args: *const *mut DeoptFrame,
    ) -> pair<raw_hash_set_4141_iterator, bool> {
        DecomposeValue_e18c(f, args)
    }
}

impl FlatHashSetPolicy<*mut Phi> {
    #[inline]
    pub unsafe fn container_internal_apply_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_585_d4c6a(
        f: *mut raw_hash_set_7646_EmplaceDecomposable,
        args: *const *mut Phi,
    ) -> pair<raw_hash_set_7646_iterator, bool> {
        container_internal_DecomposeValue_EmplaceDecomposable_Phi_ptr_ref_EmplaceDecomposable_ref_Phi_ptr_ref_314_9a7a3(
            f, args,
        )
    }
}

impl FlatHashSetPolicy<*mut VirtualObject> {
    #[inline]
    pub unsafe fn apply_108b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashSetPolicy<*mut VirtualObject>>,
        args: *mut *mut VirtualObject,
    ) -> pair<raw_hash_set_8a44_iterator, bool> {
        DecomposeValue_b64c(f, args)
    }
}
