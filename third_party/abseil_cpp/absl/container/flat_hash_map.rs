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
// File: flat_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `flat_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`.
//
// `flat_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_map.h

use crate::include::v8_maybe::{Dtor, NewWithZone, OpAssign};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAt, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{NewPiecewiseConstructT, pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{New, NewMove};
use crate::third_party::abseil_cpp::absl::container::internal::{common_policy_traits, container_memory};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{ConstructAllocateOp, Element};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    CallMutablePage, CallWithLhsHeapObjectHeader, EqualElement, HashKey, decompose_pair, decompose_pair_ref_2,
    map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    AssignMove, FindOrPrepareInsert, raw_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    CommonFields, CreateDefault, EmplaceDecomposable, EqualToAstRawString, FindOrPrepareInsertSmall, POf,
    RawHashSetHash, RawHashSetIteratorZoneAllocator, ToSlot, Value_2, raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocatorFastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::utility::{PairI32ConstASTNode, PairStringBasicStringMoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetFastTypeIdType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::memory::AllocatorHeapObjectTagged;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairBasicBlock, PairIsolatePtrPooledPage, PairIsolatePtrPooledVirtualMemory, PairMutablePage, PairStringV,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyStoreObservability,
    SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorBasicBlock, ZoneAllocatorDeoptFrame, ZoneAllocatorI32OpIndex, ZoneAllocatorNodeBase,
    ZoneAllocatorOpIndexBool, ZoneAllocatorOpIndexMapMaskAndOr, ZoneAllocatorOpIndexPair,
    ZoneAllocatorOpIndexValueType, ZoneAllocatorPhi,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    decompose_pair_3, decompose_pair_emplace_decomposable_ref, decompose_pair_isolate,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetAllocateOp, RawHashSetBaseData, RawHashSetBasePage, RawHashSetBasicBlockBasicBlockFlatHashMapPolicy,
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2, RawHashSetBasicBlockInlinedAllocation,
    RawHashSetBasicBlockValueNode, RawHashSetBlockIndex, RawHashSetBlockPhis, RawHashSetBool,
    RawHashSetCandidateStatus, RawHashSetElidedStringPart, RawHashSetHeapObject, RawHashSetI32, RawHashSetIsize,
    RawHashSetKey, RawHashSetMapMaskAndOr, RawHashSetMaybeSnapshot, RawHashSetOpIndexDoublyThreadedList,
    RawHashSetOpIndexSnapshotTableKey, RawHashSetOpIndexZoneVector, RawHashSetPhiFlatHashMapPolicy, RawHashSetPhiPair,
    RawHashSetRegister, RawHashSetSnapshotTableSnapshot, RawHashSetSourcePosition, RawHashSetStoreObservability,
    RawHashSetStringEscapeAnalysisReducerDeduplicator, RawHashSetU32AllocateOp, RawHashSetU32U32FlatHashMapPolicy,
    RawHashSetValueNodeLoadTaggedField, RawHashSetValueNodeSnapshotTableKey,
    RawHashSetValueNodeValueNodeFlatHashMapPolicy, RawHashSetValueType, RawHashSetVariable, raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::AllocatorStringPairFn;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetI8;

/// -----------------------------------------------------------------------------
/// absl::flat_hash_map
/// -----------------------------------------------------------------------------
///
/// An `absl::flat_hash_map<K, V>` is an unordered associative container which
/// has been optimized for both speed and memory footprint in most common use
/// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
/// the following notable differences:
///
/// * Requires keys that are CopyConstructible
/// * Requires values that are MoveConstructible
/// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
///   `insert()`, provided that the map is provided a compatible heterogeneous
///   hashing function and equality operator. See below for details.
/// * Invalidates any references and pointers to elements within the table after
///   `rehash()` and when the table is moved.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash map.
/// * Returns `void` from the `erase(iterator)` overload.
/// * Constructors accept reservation size as an optional argument instead of
///   bucket count. Reservation size is the number of elements that fits in the
///   map before rehash.
/// * insert/emplace and other modification functions return special iterator
///   that doesn't support iteration. std::next(it) for such iterators would
///   always point to the end().
///
/// TODO(b/519468416): copy redacted version of notable differences to
/// node_hash* files.
///
/// By default, `flat_hash_map` uses the `absl::Hash` hashing framework.
/// All fundamental and Abseil types that support the `absl::Hash` framework have
/// a compatible equality operator for comparing insertions into `flat_hash_map`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::flat_hash_map` at interface boundaries in dynamically loaded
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
/// NOTE: A `flat_hash_map` stores its value types directly inside its
/// implementation array to avoid memory indirection. Because a `flat_hash_map`
/// is designed to move data when rehashed, map values will not retain pointer
/// stability. If you require pointer stability, or if your values are large,
/// consider using `absl::flat_hash_map<Key, std::unique_ptr<Value>>` instead.
/// If your types are not moveable or you require pointer stability for keys,
/// consider `absl::node_hash_map`.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a flat hash map of three strings (that map to strings)
///   absl::flat_hash_map<std::string, std::string> ducks =
///     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
///
///   // Insert a new element into the flat hash map
///   ducks.insert({"d", "donald"});
///
///   // Force a rehash of the flat hash map
///   ducks.rehash(0);
///
///   // Find the element with the key "b"
///   std::string search_key = "b";
///   auto result = ducks.find(search_key);
///   if (result != ducks.end()) {
///     std::cout << "Result: " << result->second << std::endl;
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map<K, V, Hash, Eq, Allocator, T> {
    pub base: raw_hash_map<T>,
    pub _of: PhantomData<(K, V, Hash, Eq, Allocator)>,
}

#[cfg(feature = "unittests")]
pub type FlatHashMapFn = flat_hash_map<
    FastTypeIdType,
    Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    Hash<FastTypeIdType>,
    equal_to<FastTypeIdType>,
    AllocatorFastTypeIdType,
    RawHashSetFastTypeIdType,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy> flat_hash_map<K, V, Hash, Eq, Allocator, T> {
    #[inline]
    pub unsafe fn new_move<const N: bool, U: Copy, W: Copy, X: Copy>(other: *mut Self) -> Self
    where
        T: NewMove<N, U, W, X, false>,
    {
        Self { base: raw_hash_map::<T>::new_move::<N, U, W, X>(other as *mut raw_hash_map<T>), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(this: *mut Self)
    where
        T: flat_hash_set::Destroy<N>,
    {
        raw_hash_map::<T>::destroy::<N>(this as *mut raw_hash_map<T>);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: AssignMove,
    {
        raw_hash_map::<T>::assign_move(this as *mut raw_hash_map<T>, other as *mut raw_hash_map<T>);
        this
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapTraceDescriptor = flat_hash_map<
    *const HeapObjectHeader,
    TraceDescriptor,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    allocator<pair<*const HeapObjectHeader, TraceDescriptor>>,
    raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapWrapperInfo = flat_hash_map<
    *const HeapObjectHeader,
    WrapperInfo,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    allocator<pair<*const HeapObjectHeader, WrapperInfo>>,
    raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryHeapObjectHeader = flat_hash_map<
    *const HeapObjectHeader,
    *mut HeapEntry,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    allocator<pair<*const HeapObjectHeader, *mut HeapEntry>>,
    raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapNode = flat_hash_map<
    *const Node,
    *mut Node,
    HashEqHash<*const Node>,
    HashEqEq<*const Node>,
    allocator<pair<*const Node, *mut Node>>,
    raw_hash_set_2<FlatHashMapPolicy<*const Node, *mut Node>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapI32AstRawString = flat_hash_map<
    *const AstRawString,
    i32,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocator<pair<*const AstRawString, i32>>,
    RawHashSetI32,
>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<
        K,
        V,
        Hash,
        Eq,
        ZoneAllocator<pair<K, V>>,
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>,
    >
{
    #[inline]
    pub unsafe fn construct<const N: bool>(this: *mut Self, p1: usize, p2: Hash, p3: Eq, p4: ZoneAllocator<pair<K, V>>)
    where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<K, V>: Value_2<Hash, Eq, ZoneAllocator<pair<K, V>>>,
    {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>>::construct::<N>(
            this as *mut raw_hash_map<raw_hash_set<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>>,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapSourcePosition = flat_hash_map<
    *const Instruction,
    SourcePosition,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
    ZoneAllocator<pair<*const Instruction, SourcePosition>>,
    RawHashSetSourcePosition,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapAllocateOp = flat_hash_map<
    *const AllocateOp,
    *const AllocateOp,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>,
    RawHashSetAllocateOp,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapU32AllocateOp = flat_hash_map<
    *const AllocateOp,
    u32,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocator<pair<*const AllocateOp, u32>>,
    RawHashSetU32AllocateOp,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockBasicBlock = flat_hash_map<
    *const BasicBlock,
    *const BasicBlock,
    HashEqHash<*const BasicBlock>,
    HashEqEq<*const BasicBlock>,
    ZoneAllocator<pair<*const BasicBlock, *const BasicBlock>>,
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapNodeInfo = flat_hash_map<
    *const NodeBase,
    MaglevGraphLabellerNodeInfo,
    HashEqHash<*const NodeBase>,
    HashEqEq<*const NodeBase>,
    allocator<pair<*const NodeBase, MaglevGraphLabellerNodeInfo>>,
    raw_hash_set_2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeBasePage = flat_hash_map<
    *mut BasePage,
    isize,
    hash<*mut BasePage>,
    HashEqEq<*mut BasePage>,
    allocator<pair<*mut BasePage, isize>>,
    RawHashSetBasePage,
>;

pub type FlatHashMapI32I32 = flat_hash_map<
    i32,
    i32,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, i32>>,
>;

impl<K: Copy, V: Copy>
    flat_hash_map<K, V, Hash<K>, equal_to<K>, allocator<pair<K, V>>, raw_hash_set_2<FlatHashMapPolicy<K, V>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        raw_hash_map::destroy_3(this as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<K, V>>>);
    }

    /// Constructors and Assignment Operators
    ///
    /// A flat_hash_map supports the same overload set as `std::unordered_map`
    /// for construction and assignment:
    ///
    /// *  Default constructor
    ///
    ///    // No allocation for the table's elements is made.
    ///    absl::flat_hash_map<int, std::string> map1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::flat_hash_map<int, std::string> map2 =
    ///       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    ///
    /// * Copy constructor
    ///
    ///   absl::flat_hash_map<int, std::string> map3(map2);
    ///
    /// * Copy assignment operator
    ///
    ///   // Hash functor and Comparator are copied as well
    ///   absl::flat_hash_map<int, std::string> map4;
    ///   map4 = map3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::flat_hash_map<int, std::string> map5(std::move(map4));
    ///
    ///   // After the move, map4 is in a valid but unspecified state. The only
    ///   // operations guaranteed to be safe on a moved-from map are destruction,
    ///   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    ///   // iteration) results in undefined behavior.
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::flat_hash_map<int, std::string> map6;
    ///   map6 = std::move(map5);
    ///
    ///   // Same moved-from guarantees apply to map5 after this operation.
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::flat_hash_map<int, std::string> map7(v.begin(), v.end());
    ///
    /// * from_range constructor (C++23)
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::flat_hash_map<int, std::string> map8(std::from_range, v);
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: raw_hash_map::new::<true>(), _of: PhantomData } }
}

#[cfg(feature = "unittests")]
pub type FlatHashMapASTNode = flat_hash_map<
    i32,
    vector<*mut ASTNode, allocator<*mut ASTNode>>,
    Hash<i32>,
    equal_to<i32>,
    allocator<PairI32ConstASTNode>,
    raw_hash_set_2<FlatHashMapPolicyASTNode>,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, raw_hash_set_2<FlatHashMapPolicy<K, V>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        raw_hash_set_2<FlatHashMapPolicy<K, V>>: POf,
    {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<K, V>>>::destroy_2(
            this as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<K, V>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexDoublyThreadedList = flat_hash_map<
    i32,
    DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocatorI32OpIndex,
    RawHashSetOpIndexDoublyThreadedList,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryI32 = flat_hash_map<
    i32,
    *mut HeapEntry,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, *mut HeapEntry>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, *mut HeapEntry>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets = flat_hash_map<
    i32,
    GapMoveTargets<Register>,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, GapMoveTargets<Register>>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets_2 = flat_hash_map<
    i32,
    GapMoveTargetsRegister,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, GapMoveTargetsRegister>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets_3 = flat_hash_map<
    i32,
    GapMoveTargets<XMMRegister>,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, GapMoveTargets<XMMRegister>>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapI32DFAState = flat_hash_map<
    *mut DFAState,
    i32,
    HashEqHash<*mut DFAState>,
    HashEqEq<*mut DFAState>,
    allocator<pair<*mut DFAState, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<*mut DFAState, i32>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapI32Regexp = flat_hash_map<
    *mut Regexp,
    i32,
    HashEqHash<*mut Regexp>,
    HashEqEq<*mut Regexp>,
    allocator<pair<*mut Regexp, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapStringView = flat_hash_map<
    *mut Scope,
    FlatHashSetStringView,
    HashEqHash<*mut Scope>,
    HashEqEq<*mut Scope>,
    allocator<pair<*mut Scope, FlatHashSetStringView>>,
    raw_hash_set_2<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapStoreObservability = flat_hash_map<
    pair<OpIndex, i32>,
    SnapshotTableKeyStoreObservability,
    Hash<pair<OpIndex, i32>>,
    equal_to<pair<OpIndex, i32>>,
    ZoneAllocatorOpIndexPair,
    RawHashSetStoreObservability,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapFnPair = flat_hash_map<
    string,
    pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    StringHash,
    StringEq,
    AllocatorStringPairFn,
    RawHashSetI8,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapString = flat_hash_map<
    string,
    string,
    StringHash,
    StringEq,
    allocator<pair<string, string>>,
    raw_hash_set_2<FlatHashMapPolicy<string, string>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapMoveOnlyAny = flat_hash_map<
    string,
    unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>,
    StringHash,
    StringEq,
    allocator<PairStringBasicStringMoveOnlyAny>,
    raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryString = flat_hash_map<
    string,
    *mut HeapEntry,
    StringHash,
    StringEq,
    allocator<pair<string, *mut HeapEntry>>,
    raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapBinding = flat_hash_map<
    string_view,
    *mut Binding,
    StringHash,
    StringEq,
    allocator<pair<string_view, *mut Binding>>,
    raw_hash_set_2<FlatHashMapPolicy<string_view, *mut Binding>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapU32U32 =
    flat_hash_map<u32, u32, Hash<u32>, equal_to<u32>, ZoneAllocator<pair<u32, u32>>, RawHashSetU32U32FlatHashMapPolicy>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy>
    flat_hash_map<
        K,
        V,
        Hash<K>,
        equal_to<K>,
        ZoneAllocator<pair<K, V>>,
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: POf,
    {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>>::destroy_2(this as *mut raw_hash_map<raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>>);
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryU32 = flat_hash_map<
    u32,
    *mut HeapEntry,
    Hash<u32>,
    equal_to<u32>,
    allocator<pair<u32, *mut HeapEntry>>,
    raw_hash_set_2<FlatHashMapPolicy<u32, *mut HeapEntry>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapSnapshotTableSnapshotU32 = flat_hash_map<
    u32,
    SnapshotTableSnapshot<*mut ValueNode>,
    Hash<u32>,
    equal_to<u32>,
    allocator<pair<u32, SnapshotTableSnapshot<*mut ValueNode>>>,
    raw_hash_set_2<FlatHashMapPolicy<u32, SnapshotTableSnapshot<*mut ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapRegallocLoopInfo = flat_hash_map<
    u32,
    RegallocLoopInfo,
    Hash<u32>,
    equal_to<u32>,
    allocator<pair<u32, RegallocLoopInfo>>,
    raw_hash_set_2<FlatHashMapPolicy<u32, RegallocLoopInfo>>,
>;

pub type FlatHashMapI32Usize = flat_hash_map<
    usize,
    i32,
    Hash<usize>,
    equal_to<usize>,
    allocator<pair<usize, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<usize, i32>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapNumber = flat_hash_map<
    usize,
    Handle<HeapNumber>,
    Hash<usize>,
    equal_to<usize>,
    allocator<pair<usize, Handle<HeapNumber>>>,
    raw_hash_set_2<FlatHashMapPolicy<usize, Handle<HeapNumber>>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapSnapshotSourceScopeData = flat_hash_map<
    SnapshotScopeId,
    *mut SnapshotSourceScopeData,
    Hash<SnapshotScopeId>,
    equal_to<SnapshotScopeId>,
    allocator<pair<SnapshotScopeId, *mut SnapshotSourceScopeData>>,
    raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledVirtualMemory = flat_hash_map<
    *mut Isolate,
    vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
    HashEqHash<*mut Isolate>,
    HashEqEq<*mut Isolate>,
    allocator<PairIsolatePtrPooledVirtualMemory>,
    raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledPage = flat_hash_map<
    *mut Isolate,
    vector<PooledPage, allocator<PooledPage>>,
    HashEqHash<*mut Isolate>,
    HashEqEq<*mut Isolate>,
    allocator<PairIsolatePtrPooledPage>,
    raw_hash_set_2<FlatHashMapPolicyPooledPage>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapTypedSlots = flat_hash_map<
    *mut MutablePage,
    unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    HashMutablePage,
    HashEqEq<*mut MutablePage>,
    allocator<PairMutablePage>,
    RawHashSetHash<FlatHashMapPolicyTypedSlots, HashMutablePage>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapObject = flat_hash_map<
    TaggedHeapObject,
    SmallVector<TaggedHeapObject, 1>,
    ObjectHasher,
    KeyEqualSafe,
    AllocatorHeapObjectTagged,
    RawHashSetHeapObject,
>;

pub type FlatHashMapU32WasmCodePointer = flat_hash_map<
    WasmCodePointer,
    u32,
    Hash<WasmCodePointer>,
    equal_to<WasmCodePointer>,
    allocator<pair<WasmCodePointer, u32>>,
    raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBlockPhis = flat_hash_map<
    *mut Block,
    BlockPhis,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocator<pair<*mut Block, BlockPhis>>,
    RawHashSetBlockPhis,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapVariable = flat_hash_map<
    BlockIndex,
    OptionalVariable,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<pair<BlockIndex, OptionalVariable>>,
    RawHashSetVariable,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexSnapshotTableKey = flat_hash_map<
    MemoryAddress,
    SnapshotTableKeyOpIndex,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
    RawHashSetOpIndexSnapshotTableKey,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexZoneVector = flat_hash_map<
    OpIndex,
    ZoneVector<OpIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, ZoneVector<OpIndex>>>,
    RawHashSetOpIndexZoneVector,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBaseData = flat_hash_map<
    OpIndex,
    BaseData,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BaseData>>,
    RawHashSetBaseData,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBlockIndex = flat_hash_map<
    OpIndex,
    BlockIndex,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, BlockIndex>>,
    RawHashSetBlockIndex,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBool = flat_hash_map<
    OpIndex,
    SnapshotTableKey<bool, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexBool,
    RawHashSetBool,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapMapMaskAndOr = flat_hash_map<
    OpIndex,
    SnapshotTableKey<MapMaskAndOr, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexMapMaskAndOr,
    RawHashSetMapMaskAndOr,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueType = flat_hash_map<
    OpIndex,
    SnapshotTableKey<ValueType, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexValueType,
    RawHashSetValueType,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapStringEscapeAnalysisReducerDeduplicator = flat_hash_map<
    OpIndex,
    *mut StringEscapeAnalysisReducerDeduplicator,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>,
    RawHashSetStringEscapeAnalysisReducerDeduplicator,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapElidedStringPart = flat_hash_map<
    V<String>,
    pair<ElidedStringPart, ElidedStringPart>,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringV>,
    RawHashSetElidedStringPart,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPhiPair = flat_hash_map<
    *mut BasicBlock,
    *mut ZoneVector<pair<*mut Phi, Key>>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<PairBasicBlock>,
    RawHashSetPhiPair,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapMaybeSnapshot = flat_hash_map<
    *mut BasicBlock,
    MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlock,
    RawHashSetMaybeSnapshot,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockBasicBlock_2 = flat_hash_map<
    *mut BasicBlock,
    *mut BasicBlock,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<pair<*mut BasicBlock, *mut BasicBlock>>,
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy_2,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapRegister = flat_hash_map<
    *mut DeoptFrame,
    pair<bytecode_register::Register, i32>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocatorDeoptFrame,
    RawHashSetRegister,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockInlinedAllocation = flat_hash_map<
    *mut InlinedAllocation,
    *mut BasicBlock,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocator<pair<*mut InlinedAllocation, *mut BasicBlock>>,
    RawHashSetBasicBlockInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapCandidateStatus = flat_hash_map<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>,
    RawHashSetCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeLoadTaggedField = flat_hash_map<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
    ZoneAllocator<pair<*mut LoadTaggedField, *mut ValueNode>>,
    RawHashSetValueNodeLoadTaggedField,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapSnapshotTableSnapshotNodeBase = flat_hash_map<
    *mut NodeBase,
    SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocatorNodeBase,
    RawHashSetSnapshotTableSnapshot,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapKey = flat_hash_map<
    ObjectField,
    Key,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocator<pair<ObjectField, Key>>,
    RawHashSetKey,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeSnapshotTableKey = flat_hash_map<
    *mut Phi,
    SnapshotTableKey<*mut ValueNode, NoKeyData>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocatorPhi,
    RawHashSetValueNodeSnapshotTableKey,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPhi = flat_hash_map<
    *mut Phi,
    *mut Phi,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<pair<*mut Phi, *mut Phi>>,
    RawHashSetPhiFlatHashMapPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeValueNode = flat_hash_map<
    *mut ValueNode,
    isize,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<pair<*mut ValueNode, isize>>,
    RawHashSetIsize,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockValueNode = flat_hash_map<
    *mut ValueNode,
    *mut BasicBlock,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<pair<*mut ValueNode, *mut BasicBlock>>,
    RawHashSetBasicBlockValueNode,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeValueNode = flat_hash_map<
    *mut ValueNode,
    *mut ValueNode,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>,
    RawHashSetValueNodeValueNodeFlatHashMapPolicy,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy, const N: bool, U: Copy, W: Copy, X: Copy>
    NewWithZone<*mut flat_hash_map<K, V, Hash, Eq, Allocator, T>, U, N, W, X, false>
    for flat_hash_map<K, V, Hash, Eq, Allocator, T>
where
    T: NewMove<N, U, W, X, false>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self {
        flat_hash_map::<K, V, Hash, Eq, Allocator, T>::new_move::<N, U, W, X>(other)
    }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy> Dtor<(), (), (), 0, 0, 0>
    for flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, raw_hash_set_2<FlatHashMapPolicy<K, V>>>
where
    raw_hash_set_2<FlatHashMapPolicy<K, V>>: POf,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) {
        flat_hash_map::<K, V, Hash, Eq, allocator<pair<K, V>>, raw_hash_set_2<FlatHashMapPolicy<K, V>>>::destroy_2(this)
    }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy>
    OpAssign<*mut flat_hash_map<K, V, Hash, Eq, Allocator, T>, (), (), ()>
    for flat_hash_map<K, V, Hash, Eq, Allocator, T>
where
    T: AssignMove,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        flat_hash_map::<K, V, Hash, Eq, Allocator, T>::assign_move(this, other)
    }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, T: Copy> flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New<false>,
    {
        Self { base: raw_hash_map::<T>::new::<false>(), _of: PhantomData }
    }
}

/// These members are common to all template instantiations, so we factor them
/// out into this base class to avoid re-instantiating similar templates multiple
/// times, reducing compilation time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicyBase {
    pub _empty: u8,
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply<F: Copy, Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        f: T,
        args: *mut pair<U, V>,
    ) -> W
    where
        T: DecomposePair<U, V, W, F, Args0, X>,
    {
        <T as DecomposePair<U, V, W, F, Args0, X>>::decompose_pair(f, args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_isolate<T: Copy>(
        f: *mut EqualElement<*mut rt::c_void, HashEqEq<*mut Isolate>>,
        args: *mut pair<*mut Isolate, vector<T, allocator<T>>>,
    ) -> bool {
        decompose_pair_isolate(f, args)
    }

    #[inline]
    pub unsafe fn apply_2<F: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        f: *mut F,
        args: *mut pair<T, U>,
    ) -> V
    where
        F: CallWithLhsHeapObjectHeader<*const T, *const T, U, V, T, W, X, Y, ()>,
    {
        decompose_pair::<_, _, _, _, W, X, Y>(f, args)
    }

    #[inline]
    pub unsafe fn apply_pair<F: Copy, T: Copy, U: Copy, V: Copy>(f: F, args: *mut pair<T, U>) -> V
    where
        F: CallMutablePage<T, U, V, *const T, *mut U>,
    {
        decompose_pair_ref_2(f, args)
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable<
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        f: *mut EmplaceDecomposable<T>,
        args: U,
        args_2: *mut V,
    ) -> pair<W, bool>
    where
        *mut EmplaceDecomposable<T>: DecomposePairEmplaceDecomposable<U, V, W, Args0, Args1, X, Y>,
    {
        <*mut EmplaceDecomposable<T> as DecomposePairEmplaceDecomposable<U, V, W, Args0, Args1, X, Y>>::decompose_pair(
            f, args, args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_ptr<Args1: Copy, T: Copy, U: Copy>(
        f: *mut EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<*const T, U>>>,
        args: *mut *const T,
        args_2: *mut U,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<*const T, U>, map_slot_type<*const T, U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<*const T, U>>:
            FindOrPrepareInsert<*const T, map_slot_type<*const T, U>, (), (), (), (), ()>,
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        decompose_pair_emplace_decomposable_ref::<Args1, T, U>(f, args, args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_3<T: Copy, U: Copy>(
        f: *mut EmplaceDecomposable<
            raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        >,
        args: *mut pair<T, U>,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            Hash<T>,
            equal_to<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()>
                + EqualToAstRawString<T, map_slot_type<T, U>, T, ()>
                + ToSlot<map_slot_type<T, U>>,
        HashWithSeed: container_memory::Hash<T, T, Hash<T>>,
        FlatHashMapPolicy<T, U>: Value_2<Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<Hash<T>, T, true, 0>, HashKey<Hash<T>, T, true, 0>>,
        *mut pair<T, U>: ConstructAt<T, *mut U, T, U> + ConstructAt<T, *mut U, T, U>,
    {
        decompose_pair_3::<T, U>(f, args)
    }

    #[inline]
    pub unsafe fn value_mut<K: Copy, V: Copy>(kv: *mut pair<K, V>) -> *mut V { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value<K: Copy, V: Copy>(kv: *const pair<K, V>) -> *const V { &raw const (*kv).second }
}

pub trait DecomposePair<T, U, V, F, Pair, W>: Sized {
    unsafe fn decompose_pair(f: Self, p: *mut pair<T, U>) -> V;
}

pub trait DecomposePairEmplaceDecomposable<T, U, V, K, V_2, W, X>: Sized {
    unsafe fn decompose_pair(f: Self, k: T, v: *mut U) -> pair<V, bool>;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, F: Copy, Args0: Copy, X: Copy>
    Apply<T, *mut pair<U, V>, W, F, Args0, X, (), (), ()> for FlatHashMapPolicyBase
where
    T: DecomposePair<U, V, W, F, Args0, X>,
{
    #[inline(always)]
    unsafe fn apply(f: T, args: *mut pair<U, V>) -> W {
        FlatHashMapPolicyBase::apply::<F, Args0, T, U, V, W, X>(f, args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy<K, V> {
    pub _empty: u8,
    pub _of: PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicyASTNode = FlatHashMapPolicy<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicyMoveOnlyAny = FlatHashMapPolicy<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPooledVirtualMemory =
    FlatHashMapPolicy<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPooledPage = FlatHashMapPolicy<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyTypedSlots =
    FlatHashMapPolicy<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyElidedStringPart = FlatHashMapPolicy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPhi = FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

impl<K: Copy, V: Copy> FlatHashMapPolicy<K, V> {
    #[inline]
    pub unsafe fn construct<Allocator: Copy, Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: T,
        args_2: *mut U,
    ) where
        map_slot_policy<K, V>: Construct<Allocator, K, V, T, U, Args0, Args1>,
    {
        <map_slot_policy<K, V> as Construct<Allocator, K, V, T, U, Args0, Args1>>::construct(
            alloc_, slot, args, args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_piecewise_construct_t<Allocator: Copy, Args1: Copy, Args2: Copy, T: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) where
        map_slot_policy<K, V>: ConstructBasicBlock<Allocator, K, V, Args1, Args2, T>,
    {
        <map_slot_policy<K, V> as ConstructBasicBlock<Allocator, K, V, Args1, Args2, T>>::construct(
            alloc_, slot, args, args_2, args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator<Args0: Copy, Args1: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_2: *mut Args1,
    ) where
        *mut pair<K, V>: ConstructAt<K, *mut Args1, Args0, Args1> + ConstructAt<K, *mut Args1, Args0, Args1>,
    {
        map_slot_policy::<K, V>::construct_ptr_ptr_zone_allocator_move::<Args0, Args1>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_allocator<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_2: *mut V,
    ) where
        *mut pair<K, V>: ConstructAt<T, *mut V, *const T, V> + ConstructAt<T, *mut V, *const T, V>,
    {
        map_slot_policy::<K, V>::construct_ptr_ptr_allocator_move_2::<T>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator_piecewise_construct_t<Args1: Copy, T: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut tuple_0,
    ) where
        pair<K, V>: NewPiecewiseConstructT<Args1, T> + NewPiecewiseConstructT<Args1, T>,
    {
        map_slot_policy::<K, V>::construct_ptr_zone_allocator::<Args1, T>(alloc_, slot, args, args_2, args_3);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy<Allocator: Copy>(alloc_: *mut Allocator, slot: *mut map_slot_type<K, V>) -> false_type
    where
        map_slot_policy<K, V>: Destroy<Allocator, map_slot_type<K, V>>,
    {
        <map_slot_policy<K, V> as Destroy<Allocator, map_slot_type<K, V>>>::destroy(alloc_, slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type {
        map_slot_policy::transfer_pair_allocator(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer<Allocator: Copy, const N: bool>(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        map_slot_policy<K, V>: Transfer<Allocator, K, V, N>,
    {
        <map_slot_policy<K, V> as Transfer<Allocator, K, V, N>>::transfer(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Ctor<*mut V, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        map_slot_policy::<K, V>::transfer_pair_zone_allocator(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator_2<const N: usize>(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type
    where
        V: Ctor<*mut V, N, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        map_slot_policy::<K, V>::transfer::<N>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type {
        map_slot_policy::transfer_pair_zone_allocator_2::<N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type<K, V>) -> *mut pair<K, V> { &raw mut (*slot).value }
}

impl<T: Copy, V: Copy> FlatHashMapPolicy<*const T, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_2: *mut V,
    ) where
        *mut pair<*const T, V>:
            ConstructAt<*const T, *mut V, *mut *const T, Args1> + ConstructAt<*const T, *mut V, *mut *const T, Args1>,
    {
        map_slot_policy::<*const T, V>::construct_ptr_map_slot_type::<Args1>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair(
        alloc_: *mut allocator<pair<*const T, V>>,
        new_slot: *mut map_slot_type<*const T, V>,
        old_slot: *mut map_slot_type<*const T, V>,
    ) -> false_type {
        map_slot_policy::transfer_ptr(alloc_, new_slot, old_slot)
    }
}

impl<V: Copy> FlatHashMapPolicy<i32, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_i32(
        alloc_: *mut allocator<pair<i32, V>>,
        slot: *mut map_slot_type<i32, V>,
        args: *const piecewise_construct_t,
        args_2: *mut tuple_1<*const i32>,
        args_3: *mut tuple_0,
    ) where
        V: lazy_instance::Construct,
    {
        map_slot_policy::<i32, V>::construct_ptr_i32(alloc_, slot, args, args_2, args_3);
    }
}

impl<V: Copy> FlatHashMapPolicy<string, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: *mut allocator<pair<string, V>>,
        new_slot: *mut map_slot_type<string, V>,
        old_slot: *mut map_slot_type<string, V>,
    ) -> false_type {
        map_slot_policy::transfer_string_pair(alloc_, new_slot, old_slot)
    }
}

pub trait Construct<Allocator, K, V, T, U, Args0, Args1>: Sized {
    unsafe fn construct(alloc_: *mut Allocator, slot: *mut map_slot_type<K, V>, args: T, args_2: *mut U);
}

pub trait ConstructBasicBlock<Allocator, K, V, Args1, Args2, T>: Sized {
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    );
}

impl<Allocator: Copy, K: Copy, V: Copy, Args1: Copy, Args2: Copy, T: Copy>
    ConstructAllocateOp<
        Allocator,
        map_slot_type<K, V>,
        *const piecewise_construct_t,
        *mut Args1,
        *mut Args2,
        Args1,
        Args2,
        T,
    > for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: ConstructBasicBlock<Allocator, K, V, Args1, Args2, T>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_2: *mut Args1,
        args_3: *mut Args2,
    ) {
        FlatHashMapPolicy::<K, V>::construct_piecewise_construct_t::<Allocator, Args1, Args2, T>(
            alloc_, slot, args, args_2, args_3,
        )
    }
}

pub trait Destroy<T, U>: Sized {
    unsafe fn destroy(alloc_: *mut T, slot: *mut U) -> false_type;
}

impl<Allocator: Copy, K: Copy, V: Copy> Destroy<Allocator, map_slot_type<K, V>> for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: Destroy<Allocator, map_slot_type<K, V>>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut Allocator, slot: *mut map_slot_type<K, V>) -> false_type {
        FlatHashMapPolicy::<K, V>::destroy::<Allocator>(alloc_, slot)
    }
}

pub trait Transfer<Allocator, K, V, const N: bool>: Sized {
    unsafe fn transfer(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type;
}

impl<Allocator: Copy, K: Copy, V: Copy, const N: bool> common_policy_traits::Transfer<Allocator, map_slot_type<K, V>, N>
    for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: Transfer<Allocator, K, V, N>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> false_type {
        FlatHashMapPolicy::<K, V>::transfer::<Allocator, N>(alloc_, new_slot, old_slot)
    }
}

impl<K: Copy, V: Copy> Element<map_slot_type<K, V>, pair<K, V>> for FlatHashMapPolicy<K, V> {
    #[inline(always)]
    unsafe fn element(slot: *mut map_slot_type<K, V>) -> *mut pair<K, V> { FlatHashMapPolicy::<K, V>::element(slot) }
}
