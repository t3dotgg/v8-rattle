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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::DestroyWithAlloc;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    CallWithHeapObjectHeader, CallWithLhs, EqualElement, HashElement, decompose_value_emplace_decomposable,
    decompose_value_equal_element, decompose_value_hash_element, is_destruction_trivial,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    DtorPolicy, EmplaceDecomposable, FindOrPrepareInsert, GetDeallocBackingArrayFn, POf, ROf, Value_2, raw_hash_set_2,
    raw_hash_set_2_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "unittests")]
use crate::lib::functional::{EqualToI32, EqualToU16, EqualToU8};
#[cfg(feature = "unittests")]
use crate::lib::memory::{AllocatorI32DictionaryEntry, AllocatorU16DictionaryEntry, AllocatorU8DictionaryEntry};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashI32, HashU16, HashU8};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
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
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, Phi, ValueNode, VirtualObject};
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
use crate::src::zone::zone_containers::Destroy;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetDeoptFrame, RawHashSetJSObject, RawHashSetNone,
    RawHashSetObjectHasher, RawHashSetPhiFlatHashSetPolicy, RawHashSetU32U32FlatHashSetPolicy,
    RawHashSetValueNodeValueNodeFlatHashSetPolicy, RawHashSetVirtualObject, raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{StringEq, StringHash};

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
    pub _of: PhantomData<(T, Hash, Eq, Allocator)>,
}

rt::derives!([T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy] flat_hash_set<T, Hash, Eq, Allocator, U>, base: U);

#[cfg(feature = "v8")]
pub type FlatHashSetHeapObjectHeader = flat_hash_set<
    Ptr<HeapObjectHeader>,
    HashEqHash<Ptr<HeapObjectHeader>>,
    HashEqEq<Ptr<HeapObjectHeader>>,
    allocator<Ptr<HeapObjectHeader>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    flat_hash_set<
        Ptr<T>,
        HashEqHash<Ptr<T>>,
        HashEqEq<Ptr<T>>,
        allocator<Ptr<T>>,
        raw_hash_set_2<FlatHashSetPolicy<Ptr<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) { raw_hash_set_2::<FlatHashSetPolicy<Ptr<T>>>::destroy_4(self); }
}

#[cfg(feature = "redline")]
pub type FlatHashSetBinding = flat_hash_set<
    Ptr<Binding>,
    HashEqHash<Ptr<Binding>>,
    HashEqEq<Ptr<Binding>>,
    allocator<Ptr<Binding>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<Binding>>>,
>;

impl<T: Copy, Hash: Copy, Eq: Copy> flat_hash_set<T, Hash, Eq, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy, const N: bool>(
        &self,
        p1: U,
        p2: U,
        p3: usize,
        p4: V,
        p5: W,
        p6: X,
    ) where
        raw_hash_set_2<FlatHashSetPolicy<T>>: Construct<U, V, W, X, N>,
    {
        <raw_hash_set_2<FlatHashSetPolicy<T>> as Construct<U, V, W, X, N>>::construct(self, p1, p2, p3, p4, p5, p6);
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set_2<FlatHashSetPolicy<T>>: POf,
    {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::destroy_2(self);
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
    pub unsafe fn new_2() -> Self { Self { base: raw_hash_set_2::new::<false>(), _of: PhantomData } }
}

#[cfg(feature = "redline")]
pub type FlatHashSetNode = flat_hash_set<
    Ptr<Node>,
    HashEqHash<Ptr<Node>>,
    HashEqEq<Ptr<Node>>,
    allocator<Ptr<Node>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<Node>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetAstRawString = flat_hash_set<
    Ptr<AstRawString>,
    HashEqHash<Ptr<AstRawString>>,
    HashEqEq<Ptr<AstRawString>>,
    allocator<Ptr<AstRawString>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<AstRawString>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetPackNode = flat_hash_set<
    Ptr<PackNode>,
    HashEqHash<Ptr<PackNode>>,
    HashEqEq<Ptr<PackNode>>,
    allocator<Ptr<PackNode>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<PackNode>>>,
>;

impl<T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy> flat_hash_set<T, Hash, Eq, Allocator, U> {
    #[inline]
    pub unsafe fn new_move<const N: bool, V: Copy, W: Copy, X: Copy, const M: bool>(other: Ptr<Self>) -> Self
    where
        U: NewMove<N, V, W, X, M>,
    {
        Self { base: <U as NewMove<N, V, W, X, M>>::new_move(other.cast()), _of: PhantomData }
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

impl<T: Copy> flat_hash_set<T, Hash<T>, equal_to<T>, allocator<T>, raw_hash_set_2<FlatHashSetPolicy<T>>> {
    #[inline]
    pub unsafe fn destroy<const N: u32, const M: u16>(&self)
    where
        DtorPolicy: ROf<N, M>,
        raw_hash_set_2<FlatHashSetPolicy<T>>: GetDeallocBackingArrayFn,
    {
        raw_hash_set_2::<FlatHashSetPolicy<T>>::destroy_3::<N, M>(self);
    }
}

#[cfg(feature = "unittests")]
pub type FlatHashSetDFAState = flat_hash_set<
    Ptr<DFAState>,
    StateHash,
    StateEqual,
    allocator<Ptr<DFAState>>,
    raw_hash_set_2_2<FlatHashSetPolicy<Ptr<DFAState>>, StateHash, StateEqual>,
>;

impl<T: Copy, Hash: Copy, Eq: Copy>
    flat_hash_set<T, Hash, Eq, allocator<T>, raw_hash_set_2_2<FlatHashSetPolicy<T>, Hash, Eq>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(&self) { raw_hash_set_2_2::<FlatHashSetPolicy<T>, Hash, Eq>::destroy(self); }
}

#[cfg(feature = "unittests")]
pub type FlatHashSetPrefilter = flat_hash_set<
    Ptr<Prefilter>,
    PrefilterHash,
    PrefilterEqual,
    allocator<Ptr<Prefilter>>,
    raw_hash_set_2_2<FlatHashSetPolicy<Ptr<Prefilter>>, PrefilterHash, PrefilterEqual>,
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
    pub unsafe fn construct(&self, p1: usize, p2: Hash, p3: Eq, p4: ZoneAllocator<T>)
    where
        FlatHashSetPolicy<T>: Value_2<Hash, Eq, ZoneAllocator<T>>,
    {
        raw_hash_set::<FlatHashSetPolicy<T>, Hash, Eq, ZoneAllocator<T>>::construct_with_reservation_size::<true, T>(
            self, p1, p2, p3, p4,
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
    pub unsafe fn destroy(&self)
    where
        raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>: POf,
    {
        raw_hash_set::<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>::destroy(self);
    }
}

pub type FlatHashSetU16Allocator =
    flat_hash_set<u16, Hash<u16>, equal_to<u16>, allocator<u16>, raw_hash_set_2<FlatHashSetPolicy<u16>>>;

#[cfg(feature = "v8")]
pub type FlatHashSetIsolate = flat_hash_set<
    Ptr<Isolate>,
    HashEqHash<Ptr<Isolate>>,
    HashEqEq<Ptr<Isolate>>,
    allocator<Ptr<Isolate>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<Isolate>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetNormalPage = flat_hash_set<
    Ptr<NormalPage>,
    HashEqHash<Ptr<NormalPage>>,
    HashEqEq<Ptr<NormalPage>>,
    allocator<Ptr<NormalPage>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<NormalPage>>>,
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
    Ptr<BasicBlock>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<Ptr<BasicBlock>>,
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    flat_hash_set<
        Ptr<T>,
        HashEqHash<Ptr<T>>,
        HashEqEq<Ptr<T>>,
        ZoneAllocator<Ptr<T>>,
        raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>: POf,
    {
        raw_hash_set::<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>::destroy(
            self,
        );
    }
}

#[cfg(feature = "v8")]
pub type FlatHashSetDeoptFrame = flat_hash_set<
    Ptr<DeoptFrame>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocator<Ptr<DeoptFrame>>,
    RawHashSetDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetInlinedAllocation = flat_hash_set<
    Ptr<InlinedAllocation>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    allocator<Ptr<InlinedAllocation>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<InlinedAllocation>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetPhi = flat_hash_set<
    Ptr<Phi>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<Ptr<Phi>>,
    RawHashSetPhiFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetValueNodeAllocator = flat_hash_set<
    Ptr<ValueNode>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    allocator<Ptr<ValueNode>>,
    raw_hash_set_2<FlatHashSetPolicy<Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetValueNodeZoneAllocator = flat_hash_set<
    Ptr<ValueNode>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
    RawHashSetValueNodeValueNodeFlatHashSetPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashSetVirtualObject = flat_hash_set<
    Ptr<VirtualObject>,
    HashEqHash<Ptr<VirtualObject>>,
    HashEqEq<Ptr<VirtualObject>>,
    ZoneAllocator<Ptr<VirtualObject>>,
    RawHashSetVirtualObject,
>;

pub trait Construct<InputIter, T, U, V, const N: bool>: Sized {
    unsafe fn construct(&self, first: InputIter, last: InputIter, reservation_size: usize, hash: T, eq: U, alloc_: V);
}

pub trait NewMove<const N: bool, T, U, V, const M: bool>: Sized {
    unsafe fn new_move(that: Ptr<Self>) -> Self;
}

impl<T: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, U: Copy, const N: bool, V: Copy, W: Copy, X: Copy, const M: bool>
    NewWithZone<Ptr<flat_hash_set<T, Hash, Eq, Allocator, U>>, N, V, W, X, M>
    for flat_hash_set<T, Hash, Eq, Allocator, U>
where
    U: NewMove<N, V, W, X, M>,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<flat_hash_set<T, Hash, Eq, Allocator, U>>) -> Self {
        flat_hash_set::<T, Hash, Eq, Allocator, U>::new_move::<N, V, W, X, M>(other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Destroy
    for flat_hash_set<
        T,
        Hash<T>,
        equal_to<T>,
        ZoneAllocator<T>,
        raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>,
    >
where
    raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>: POf,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        flat_hash_set::<
            T,
            Hash<T>,
            equal_to<T>,
            ZoneAllocator<T>,
            raw_hash_set<FlatHashSetPolicy<T>, Hash<T>, equal_to<T>, ZoneAllocator<T>>,
        >::destroy(self)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Destroy
    for flat_hash_set<
        Ptr<T>,
        HashEqHash<Ptr<T>>,
        HashEqEq<Ptr<T>>,
        ZoneAllocator<Ptr<T>>,
        raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
    >
where
    raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>: POf,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        flat_hash_set::<
            Ptr<T>,
            HashEqHash<Ptr<T>>,
            HashEqEq<Ptr<T>>,
            ZoneAllocator<Ptr<T>>,
            raw_hash_set<FlatHashSetPolicy<Ptr<T>>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<Ptr<T>>>,
        >::destroy(self)
    }
}

impl<T: Copy, Hash: Copy, Eq: Copy, U: Copy> flat_hash_set<T, Hash, Eq, allocator<T>, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        U: New<true>,
    {
        Self { base: <U as New<true>>::new(), _of: PhantomData }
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
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyI32 = FlatHashSetPolicy<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyU8 = FlatHashSetPolicy<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type FlatHashSetPolicyU16 = FlatHashSetPolicy<DictionaryEntry<vector<u16, allocator<u16>>>>;

impl<T: Copy> FlatHashSetPolicy<T> {
    #[inline]
    pub unsafe fn construct<Args0: Copy, U: Copy>(alloc_: Ptr<allocator<T>>, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        allocator_traits::<allocator<T>>::construct_with_arg::<_, Args0, _, _, 0, 0, false>(*alloc_, slot, args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator<Args0: Copy, U: Copy>(alloc_: Ptr<ZoneAllocator<T>>, slot: Ptr<T>, args: U)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
    {
        allocator_traits::<ZoneAllocator<T>>::construct_with_arg::<_, Args0, _, _, 0, 0, false>(alloc_, slot, args);
    }

    /// Return std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy(alloc_: Ptr<allocator<T>>, slot: Ptr<T>) -> false_type
    where
        Ptr<T>: DestroyAt<()>,
    {
        allocator_traits::<allocator<T>>::destroy::<T, allocator<T>, ()>(*alloc_, slot);
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn element(slot: Ptr<T>) -> Ptr<T> { slot }

    #[inline]
    pub unsafe fn apply<F: Copy, Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: U, args: Ptr<V>) -> W
    where
        U: DecomposeValue<V, W, F, Args0, X>,
    {
        <U as DecomposeValue<V, W, F, Args0, X>>::decompose_value(f, args)
    }

    #[inline]
    pub unsafe fn apply_equal_element<U: Copy>(f: Ptr<EqualElement<T, U, Ptr<T>>>, args: Ptr<T>) -> bool
    where
        EqualElement<T, U, Ptr<T>>: CallWithLhs<Ptr<T>, T, Ptr<T>>,
    {
        decompose_value_equal_element(f, args)
    }

    #[inline]
    pub unsafe fn apply_hash_element<U: Copy>(f: Ptr<HashElement<U, true, 0>>, args: Ptr<T>) -> usize
    where
        HashElement<U, true, 0>: CallWithHeapObjectHeader<Ptr<T>, T, Ptr<T>>,
    {
        decompose_value_hash_element(f, args)
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable<U: Copy>(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<Self>>>,
        args: Ptr<T>,
    ) -> pair<raw_hash_set_iterator<Self, T>, bool>
    where
        raw_hash_set_2<Self>: FindOrPrepareInsert<T, T, U>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        decompose_value_emplace_decomposable::<T, U>(f, args)
    }
}

impl<T: Copy, U: Copy, Args0: Copy> common_policy_traits::Construct<allocator<T>, T, U, Args0> for FlatHashSetPolicy<T>
where
    Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn construct(alloc_: Ptr<allocator<T>>, slot: Ptr<T>, args: U) {
        FlatHashSetPolicy::<T>::construct::<Args0, U>(alloc_, slot, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Args0: Copy> common_policy_traits::Construct<ZoneAllocator<T>, T, U, Args0>
    for FlatHashSetPolicy<T>
where
    Ptr<T>: ConstructAtChunkSourceChunk<U, Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn construct(alloc_: Ptr<ZoneAllocator<T>>, slot: Ptr<T>, args: U) {
        FlatHashSetPolicy::<T>::construct_zone_allocator::<Args0, U>(alloc_, slot, args)
    }
}

impl<T: Copy> DestroyWithAlloc<allocator<T>, T> for FlatHashSetPolicy<T>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: Ptr<allocator<T>>, slot: Ptr<T>) -> false_type {
        FlatHashSetPolicy::<T>::destroy(alloc_, slot)
    }
}

impl<T: Copy> Element<T, T> for FlatHashSetPolicy<T> {
    #[inline(always)]
    unsafe fn element(slot: Ptr<T>) -> Ptr<T> { FlatHashSetPolicy::<T>::element(slot) }
}

pub trait DecomposeValue<T, U, F, Arg, V>: Sized {
    unsafe fn decompose_value(f: Self, arg: Ptr<T>) -> U;
}

impl<U: Copy, V: Copy, W: Copy, F: Copy, Args0: Copy, T: Copy, X: Copy> Apply<U, V, W, F, Args0, X>
    for FlatHashSetPolicy<T>
where
    U: DecomposeValue<V, W, F, Args0, X>,
{
    #[inline(always)]
    unsafe fn apply(f: U, args: Ptr<V>) -> W { FlatHashSetPolicy::<T>::apply::<F, Args0, U, V, W, X>(f, args) }
}
