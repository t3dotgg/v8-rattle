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

use crate::include::v8_maybe;
use crate::include::v8_maybe::{AssignMove, NewWithZone};
use crate::lib::functional::equal_to;
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::type_traits::false_type;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    CallWithArgs, decompose_value, is_destruction_trivial,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    DtorPolicy, GetDeallocBackingArrayFn, POf, ROf, Value_2, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "unittests")]
use crate::lib::functional::{EqualToI32, EqualToU16, EqualToU8};
#[cfg(feature = "unittests")]
use crate::lib::memory::{AllocatorI32DictionaryEntry, AllocatorU16DictionaryEntry, AllocatorU8DictionaryEntry};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::decompose_value_dictionary_entry;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashI32, HashU16, HashU8};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::{DFAState, StateEqual, StateHash};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::{PrefilterEqual, PrefilterHash};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{None_, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, Phi, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetDeoptFrame, RawHashSetJSObject, RawHashSetNone,
    RawHashSetObjectHasher, RawHashSetPhiFlatHashSetPolicy, RawHashSetU32U32FlatHashSetPolicy,
    RawHashSetValueNodeValueNodeFlatHashSetPolicy, raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Call, HashElement, HashKey};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, EqualTo, Value, raw_hash_set_2_2, raw_hash_set_iterator,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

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

#[cfg(feature = "v8")]
pub type FlatHashSetHeapObjectHeader = flat_hash_set<
    *const HeapObjectHeader,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    allocator<*const HeapObjectHeader>,
    raw_hash_set_2<FlatHashSetPolicy<*const HeapObjectHeader>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> flat_hash_set<T, HashEqHash<T>, HashEqEq<T>, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::destroy_4(this as *mut raw_hash_set_2<FlatHashSetPolicy<T>>);
    }
}

#[cfg(feature = "redline")]
pub type FlatHashSetBinding = flat_hash_set<
    *const Binding,
    HashEqHash<*const Binding>,
    HashEqEq<*const Binding>,
    allocator<*const Binding>,
    raw_hash_set_2<FlatHashSetPolicy<*const Binding>>,
>;

impl<T: Copy, Hash: Copy, Eq: Copy> flat_hash_set<T, Hash, Eq, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy, const N: bool>(
        this: *mut Self,
        p1: U,
        p2: U,
        p3: usize,
        p4: V,
        p5: W,
        p6: X,
    ) where
        raw_hash_set_2<FlatHashSetPolicy<T>>: Construct<U, V, W, X, N>,
    {
        <raw_hash_set_2<FlatHashSetPolicy<T>> as Construct<U, V, W, X, N>>::construct(
            this as *mut raw_hash_set_2<FlatHashSetPolicy<T>>,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        raw_hash_set_2<FlatHashSetPolicy<T>>: POf,
    {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::destroy(this as *mut raw_hash_set_2<FlatHashSetPolicy<T>>);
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: raw_hash_set_2::<FlatHashSetPolicy<T>>::new::<false>(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "redline")]
pub type FlatHashSetNode = flat_hash_set<
    *const Node,
    HashEqHash<*const Node>,
    HashEqEq<*const Node>,
    allocator<*const Node>,
    raw_hash_set_2<FlatHashSetPolicy<*const Node>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetAstRawString = flat_hash_set<
    *const AstRawString,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    allocator<*const AstRawString>,
    raw_hash_set_2<FlatHashSetPolicy<*const AstRawString>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetPackNode = flat_hash_set<
    *const PackNode,
    HashEqHash<*const PackNode>,
    HashEqEq<*const PackNode>,
    allocator<*const PackNode>,
    raw_hash_set_2<FlatHashSetPolicy<*const PackNode>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetHeapObjectHeader_2 = flat_hash_set<
    *mut HeapObjectHeader,
    HashEqHash<*mut HeapObjectHeader>,
    HashEqEq<*mut HeapObjectHeader>,
    allocator<*mut HeapObjectHeader>,
    raw_hash_set_2<FlatHashSetPolicy<*mut HeapObjectHeader>>,
>;

impl<T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy> flat_hash_set<T, Hash, Eq, Allocator, U> {
    #[inline]
    pub unsafe fn new_move<const N: bool, V: Copy, W: Copy, X: Copy, const M: bool>(other: *mut Self) -> Self
    where
        U: NewMove<N, V, W, X, M>,
    {
        Self { base: <U as NewMove<N, V, W, X, M>>::new_move(other as *mut U), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_2<const N: u32>(this: *mut Self)
    where
        U: Destroy<N>,
    {
        <U as Destroy<N>>::destroy(this as *mut U);
    }
}

#[cfg(feature = "unittests")]
pub type FlatHashSetStringDictionaryEntry = flat_hash_set<
    DictionaryEntry<string>,
    Hash<DictionaryEntry<string>>,
    equal_to<DictionaryEntry<string>>,
    allocator<DictionaryEntry<string>>,
    raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<string>>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashSetI32Vector = flat_hash_set<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    HashI32,
    EqualToI32,
    AllocatorI32DictionaryEntry,
    raw_hash_set_2<FlatHashSetPolicyI32>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashSetU8Vector = flat_hash_set<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    HashU8,
    EqualToU8,
    AllocatorU8DictionaryEntry,
    raw_hash_set_2<FlatHashSetPolicyU8>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashSetU16Vector = flat_hash_set<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    HashU16,
    EqualToU16,
    AllocatorU16DictionaryEntry,
    raw_hash_set_2<FlatHashSetPolicyU16>,
>;

pub type FlatHashSetI32Allocator =
    flat_hash_set<i32, Hash<i32>, equal_to<i32>, allocator<i32>, raw_hash_set_2<FlatHashSetPolicy<i32>>>;

impl<T: Copy, Allocator: Copy, U: Copy> flat_hash_set<T, Hash<T>, equal_to<T>, Allocator, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        U: ConstructCopy,
    {
        <U as ConstructCopy>::construct_copy(this as *mut U, other as *const U);
    }
}

impl<T: Copy> flat_hash_set<T, Hash<T>, equal_to<T>, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn destroy<const N: u32, const M: u16>(this: *mut Self)
    where
        DtorPolicy: ROf<N, M>,
        raw_hash_set_2<FlatHashSetPolicy<T>>: GetDeallocBackingArrayFn,
    {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::destroy_2::<N, M>(this as *mut raw_hash_set_2<FlatHashSetPolicy<T>>);
    }
}

#[cfg(feature = "unittests")]
pub type FlatHashSetDFAState = flat_hash_set<
    *mut DFAState,
    StateHash,
    StateEqual,
    allocator<*mut DFAState>,
    raw_hash_set_2_2<FlatHashSetPolicy<*mut DFAState>, StateHash, StateEqual>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashSetPrefilter = flat_hash_set<
    *mut Prefilter,
    PrefilterHash,
    PrefilterEqual,
    allocator<*mut Prefilter>,
    raw_hash_set_2_2<FlatHashSetPolicy<*mut Prefilter>, PrefilterHash, PrefilterEqual>,
>;

#[cfg(feature = "redline")]
pub type FlatHashSetBinding_2 = flat_hash_set<
    *mut Binding,
    HashEqHash<*mut Binding>,
    HashEqEq<*mut Binding>,
    allocator<*mut Binding>,
    raw_hash_set_2<FlatHashSetPolicy<*mut Binding>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashSetStringAllocator =
    flat_hash_set<string, StringHash, StringEq, allocator<string>, raw_hash_set_2<FlatHashSetPolicy<string>>>;

#[cfg(feature = "redline")]
pub type FlatHashSetStringView = flat_hash_set<
    string_view,
    StringHash,
    StringEq,
    allocator<string_view>,
    raw_hash_set_2<FlatHashSetPolicy<string_view>>,
>;

pub type FlatHashSetU8Allocator =
    flat_hash_set<u8, Hash<u8>, equal_to<u8>, allocator<u8>, raw_hash_set_2<FlatHashSetPolicy<u8>>>;

pub type FlatHashSetU32Allocator =
    flat_hash_set<u32, Hash<u32>, equal_to<u32>, allocator<u32>, raw_hash_set_2<FlatHashSetPolicy<u32>>>;

#[cfg(feature = "v8")]
pub type FlatHashSetU32ZoneAllocator =
    flat_hash_set<u32, Hash<u32>, equal_to<u32>, ZoneAllocator<u32>, RawHashSetU32U32FlatHashSetPolicy>;

#[cfg(feature = "v8")]
impl<T: Copy, Hash: Copy, Eq: Copy>
    flat_hash_set<T, Hash, Eq, ZoneAllocator<T>, raw_hash_set<FlatHashSetPolicy<T>, Hash, Eq, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: usize, p2: Hash, p3: Eq, p4: ZoneAllocator<T>)
    where
        FlatHashSetPolicy<T>: Value_2<Hash, Eq, ZoneAllocator<T>>,
    {
        raw_hash_set::<FlatHashSetPolicy<T>, Hash, Eq, ZoneAllocator<T>>::construct_with_reservation_size::<true, T>(
            this as *mut raw_hash_set<FlatHashSetPolicy<T>, Hash, Eq, ZoneAllocator<T>>,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    flat_hash_set<
        T,
        Hash<T>,
        equal_to<T>,
        ZoneAllocator<T>,
        raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>: POf,
    {
        raw_hash_set::<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>::destroy(
            this as *mut raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>,
        );
    }
}

pub type FlatHashSetU16Allocator =
    flat_hash_set<u16, Hash<u16>, equal_to<u16>, allocator<u16>, raw_hash_set_2<FlatHashSetPolicy<u16>>>;

#[cfg(feature = "v8")]
pub type FlatHashSetIsolate = flat_hash_set<
    *mut Isolate,
    HashEqHash<*mut Isolate>,
    HashEqEq<*mut Isolate>,
    allocator<*mut Isolate>,
    raw_hash_set_2<FlatHashSetPolicy<*mut Isolate>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetNormalPage = flat_hash_set<
    *mut NormalPage,
    HashEqHash<*mut NormalPage>,
    HashEqEq<*mut NormalPage>,
    allocator<*mut NormalPage>,
    raw_hash_set_2<FlatHashSetPolicy<*mut NormalPage>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetString =
    flat_hash_set<Tagged<String>, ObjectHasher, KeyEqualSafe, allocator<Tagged<String>>, RawHashSetObjectHasher>;

#[cfg(feature = "v8")]
pub type FlatHashSetJSObject = flat_hash_set<
    TaggedUnion<UnionCppGCManagedBase>,
    ObjectHasher,
    KeyEqualSafe,
    allocator<TaggedUnion<UnionCppGCManagedBase>>,
    RawHashSetJSObject,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetNone =
    flat_hash_set<V<None_>, Hash<V<None_>>, equal_to<V<None_>>, ZoneAllocator<V<None_>>, RawHashSetNone>;

#[cfg(feature = "v8")]
pub type FlatHashSetBasicBlock = flat_hash_set<
    *mut BasicBlock,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<*mut BasicBlock>,
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetDeoptFrame = flat_hash_set<
    *mut DeoptFrame,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<*mut DeoptFrame>,
    RawHashSetDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetPhi = flat_hash_set<
    *mut Phi,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<*mut Phi>,
    RawHashSetPhiFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetValueNode = flat_hash_set<
    *mut ValueNode,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    RawHashSetValueNodeValueNodeFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetVirtualObject = flat_hash_set<
    *mut VirtualObject,
    HashEqHash<*mut VirtualObject>,
    HashEqEq<*mut VirtualObject>,
    allocator<*mut VirtualObject>,
    raw_hash_set_2<FlatHashSetPolicy<*mut VirtualObject>>,
>;

pub trait Construct<InputIter, T, U, V, const N: bool>: Sized {
    unsafe fn construct(
        this: *mut Self,
        first: InputIter,
        last: InputIter,
        reservation_size: usize,
        hash: T,
        eq: U,
        alloc_: V,
    );
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, that: *const Self);
}

pub trait NewMove<const N: bool, T, U, V, const M: bool>: Sized {
    unsafe fn new_move(that: *mut Self) -> Self;
}

pub trait Destroy<const N: u32>: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy, const N: bool, V: Copy, W: Copy, X: Copy, const M: bool>
    NewWithZone<*mut flat_hash_set<T, Hash, Eq, Allocator, U>, V, N, W, X, M>
    for flat_hash_set<T, Hash, Eq, Allocator, U>
where
    U: NewMove<N, V, W, X, M>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self {
        flat_hash_set::<T, Hash, Eq, Allocator, U>::new_move::<N, V, W, X, M>(other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FlatHashSetHeapObjectHeader_2 as AssignMove<*mut FlatHashSetHeapObjectHeader_2, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl<T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy, const N: u32> v8_maybe::Destroy<(), (), (), 0, 0, N>
    for flat_hash_set<T, Hash, Eq, Allocator, U>
where
    U: Destroy<N>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { flat_hash_set::<T, Hash, Eq, Allocator, U>::destroy_2::<N>(this) }
}

impl<T: Copy, Hash: Copy, Eq: Copy, U: Copy> flat_hash_set<T, Hash, Eq, allocator<T>, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        U: New<true>,
    {
        Self { base: <U as New<true>>::new(), _of: std::marker::PhantomData }
    }
}

pub trait New<const N: bool>: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy, Hash: Copy, Eq: Copy> v8_maybe::New
    for flat_hash_set<T, Hash, Eq, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        flat_hash_set::<T, Hash, Eq, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>>::new_2()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashSetPolicy<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyI32 = FlatHashSetPolicy<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyU8 = FlatHashSetPolicy<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyU16 = FlatHashSetPolicy<DictionaryEntry<vector<u16, allocator<u16>>>>;

impl<T: Copy> FlatHashSetPolicy<T> {
    #[inline]
    pub unsafe fn construct(alloc_: *mut allocator<T>, slot: *mut T, args: T) {
        allocator_traits::<allocator<T>>::construct_ref_3::<allocator<T>, T>(*alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator<U: Copy>(alloc_: *mut allocator<T>, slot: *mut T, args: U)
    where
        T: NewWithZone<U, (), false, (), (), false>,
    {
        allocator_traits::<allocator<T>>::construct::<T, U, (), false, (), (), false>(*alloc_, slot, args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator(alloc_: *mut ZoneAllocator<T>, slot: *mut T, args: T) {
        allocator_traits::<ZoneAllocator<T>>::construct_ref_3::<*mut ZoneAllocator<T>, T>(alloc_, slot, args);
    }

    /// Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy(alloc_: *mut allocator<T>, slot: *mut T) -> false_type
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        allocator_traits::<allocator<T>>::destroy::<T, (), (), 0>(*alloc_, slot);
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn element(slot: *mut T) -> *mut T { slot }

    #[inline]
    pub unsafe fn apply<U: Copy, Args0: Copy, V: Copy, F: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        f: U,
        args: Args0,
    ) -> V
    where
        U: DecomposeValue<Args0, V, F, Args0, W, X, Y, Z>,
    {
        <U as DecomposeValue<Args0, V, F, Args0, W, X, Y, Z>>::decompose_value(f, args)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn apply_2<F: Copy, U: Copy, Args0: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        f: *mut F,
        args: *mut T,
    ) -> U
    where
        F: CallWithArgs<*const T, T, U, Args0, V, W, X, Y>,
    {
        decompose_value::<F, T, U, Args0, V, W, X, Y>(f, args)
    }
}

impl<T: Copy> FlatHashSetPolicy<*const T> {
    #[inline]
    pub unsafe fn construct_ptr(alloc_: *mut allocator<*const T>, slot: *mut *const T, args: *mut T) {
        allocator_traits::<allocator<*const T>>::construct_ptr_ptr(*alloc_, slot, args);
    }
}

#[cfg(feature = "v8")]
impl FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>> {
    #[inline]
    pub unsafe fn construct_js_object<T: Copy>(
        alloc_: *mut allocator<TaggedUnion<UnionCppGCManagedBase>>,
        slot: *mut TaggedUnion<UnionCppGCManagedBase>,
        args: Tagged<T>,
    ) {
        allocator_traits::<allocator<TaggedUnion<UnionCppGCManagedBase>>>::construct_tagged::<T>(*alloc_, slot, args);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> FlatHashSetPolicy<DictionaryEntry<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply_dictionary_entry(
        f: *mut EmplaceDecomposable<raw_hash_set_2<Self>>,
        args: *const DictionaryEntry<T>,
    ) -> pair<raw_hash_set_iterator<Self, DictionaryEntry<T>>, bool>
    where
        raw_hash_set_2<Self>: FindOrPrepareInsertSmallString<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>
            + crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Construct<
                DictionaryEntry<T>,
                *const DictionaryEntry<T>,
                *const DictionaryEntry<T>,
            >,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        Self: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
    {
        decompose_value_dictionary_entry::<T>(f, args)
    }
}

impl<T: Copy, U: Copy> common_policy_traits::Construct<allocator<T>, T, T, U> for FlatHashSetPolicy<T> {
    #[inline(always)]
    unsafe fn construct(alloc_: *mut allocator<T>, slot: *mut T, args: T) {
        FlatHashSetPolicy::<T>::construct(alloc_, slot, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits::Construct<ZoneAllocator<T>, T, T, U> for FlatHashSetPolicy<T> {
    #[inline(always)]
    unsafe fn construct(alloc_: *mut ZoneAllocator<T>, slot: *mut T, args: T) {
        FlatHashSetPolicy::<T>::construct_zone_allocator(alloc_, slot, args)
    }
}

impl<T: Copy> flat_hash_map::Destroy<allocator<T>, T> for FlatHashSetPolicy<T>
where
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut allocator<T>, slot: *mut T) -> false_type {
        FlatHashSetPolicy::<T>::destroy(alloc_, slot)
    }
}

impl<T: Copy> Element<T, T> for FlatHashSetPolicy<T> {
    #[inline(always)]
    unsafe fn element(slot: *mut T) -> *mut T { FlatHashSetPolicy::<T>::element(slot) }
}

pub trait DecomposeValue<T, U, F, Arg, V, W, X, Y>: Sized {
    unsafe fn decompose_value(f: Self, arg: T) -> U;
}

impl<U: Copy, Args0: Copy, V: Copy, F: Copy, T: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    Apply<U, Args0, V, F, Args0, W, X, Y, Z> for FlatHashSetPolicy<T>
where
    U: DecomposeValue<Args0, V, F, Args0, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn apply(f: U, args: Args0) -> V { FlatHashSetPolicy::<T>::apply::<U, Args0, V, F, W, X, Y, Z>(f, args) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/third_party/abseil_cpp/absl/container/flat_hash_set.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
