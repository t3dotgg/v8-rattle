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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::lib::memory;
use crate::lib::functional::equal_to;
use crate::lib::memory::{
    AllocatorI32PairI32, AllocatorUsizePairI32, AllocatorWasmCodePointer, ConstructAt, allocator, allocator_traits,
};
use crate::lib::optional::optional_2;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairStringBasicStringConstFn, PairStringBasicStringConstStringBasicStringConst, pair, piecewise_construct_t,
};
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::handles::handles::Handle;
use crate::third_party::abseil_cpp::absl::container::internal::{container_memory, raw_hash_map};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call_2, Construct_2, DecomposePair, DecomposePair_2, decompose_pair, map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    AssignMove, NewMove, RawHashMapFlatHashMapPolicy, RawHashMapI32I32, RawHashMapI32Usize, RawHashMapU32,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    CommonFields, CreateDefault, P, Value_2, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::memory::{AllocatorNodePtrPair, AllocatorScopeStringView};
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringViewBasicStringViewConstBinding;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{RawHashMapNode, RawHashMapStringView};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocatorDFAState, AllocatorI32PairASTNode, AllocatorRegexp, AllocatorSnapshotScopeId, UniquePtrMoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::{PairFastTypeIdType, PairStringBasicStringConstMoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorASTNodePtrAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapASTNode, RawHashMapI32DFAState, RawHashMapI32Regexp, RawHashMapSnapshotSourceScopeData,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToOpIndex;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorBasePagePtrPairIsize, AllocatorHeapObjectHeaderPtrPairHeapEntry,
    AllocatorHeapObjectHeaderPtrPairTraceDescriptor, AllocatorHeapObjectHeaderPtrPairWrapperInfo,
    AllocatorI32PairGapMoveTargets, AllocatorI32PairHeapEntry, AllocatorIsolatePtrPairPooledPage,
    AllocatorIsolatePtrPairPooledVirtualMemory, AllocatorMutablePageTypedSlots, AllocatorNodeBaseNodeInfo,
    AllocatorU32PairHeapEntry, AllocatorU32PairRegallocLoopInfo, UniquePtrTypedSlots,
};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseVariablePairZoneVector;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairBasicBlockPtr, PairBlockIndex, PairDeoptFramePtr, PairHeapObjectTaggedConstHeapObject,
    PairI32ConstGapMoveTargets, PairI32ConstGapMoveTargets_2, PairI32ConstOpIndex, PairNodeBasePtr,
    PairOpIndexConstBool, PairOpIndexConstMapMaskAndOr, PairOpIndexConstOpIndex, PairOpIndexConstValueType,
    PairOpIndexPairConst, PairPhiPtr, PairStringBasicStringConstHeapEntry, PairStringVConst,
    PairU32ConstSnapshotTableSnapshot, PairUsizeConstHeapNumber,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorPooledPage, VectorPooledVirtualMemory};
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
    MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyKeyDataOpIndex,
    SnapshotTableKeyMaybeRedundantStoresKeyData, SnapshotTableKeyObjectField, SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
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
    ZoneAllocator, ZoneAllocatorAllocateOpAllocateOp, ZoneAllocatorAllocateOpU32, ZoneAllocatorAstRawStringPtrPairI32,
    ZoneAllocatorBasicBlockBasicBlock, ZoneAllocatorBasicBlockBasicBlock_2, ZoneAllocatorBasicBlockPhi,
    ZoneAllocatorBlockPtrPairBlockPhis, ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus, ZoneAllocatorInstruction, ZoneAllocatorLoadTaggedField,
    ZoneAllocatorMemoryAddress, ZoneAllocatorObjectField, ZoneAllocatorOpIndexPairBaseData,
    ZoneAllocatorOpIndexPairBlockIndex, ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
    ZoneAllocatorPhi, ZoneAllocatorU32PairU32, ZoneAllocatorValueNodePtrPairBasicBlock,
    ZoneAllocatorValueNodePtrPairIsize, ZoneAllocatorValueNodePtrPairValueNode,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorPhi, ZoneVectorVariable};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapAllocateOpAllocateOp, RawHashMapAllocateOpU32, RawHashMapAstRawString, RawHashMapBasePage,
    RawHashMapBasicBlockBasicBlock, RawHashMapBasicBlockBasicBlock_2, RawHashMapBasicBlockMaybeSnapshot,
    RawHashMapBasicBlockPhi, RawHashMapBlock, RawHashMapBlockIndex, RawHashMapDeoptFrame, RawHashMapGapMoveTargets,
    RawHashMapHeapEntryHeapObjectHeader, RawHashMapHeapEntryI32, RawHashMapHeapEntryU32,
    RawHashMapI32PairZoneAllocator, RawHashMapInlinedAllocationBasicBlock, RawHashMapInlinedAllocationCandidateStatus,
    RawHashMapInstruction, RawHashMapLoadTaggedField, RawHashMapMemoryAddress, RawHashMapMutablePage,
    RawHashMapNodeBase, RawHashMapNodeInfo, RawHashMapObjectField, RawHashMapOpIndexPairPairZoneAllocator,
    RawHashMapOpIndexPairZoneAllocatorBaseData, RawHashMapOpIndexPairZoneAllocatorBlockIndex,
    RawHashMapOpIndexPairZoneAllocatorBool, RawHashMapOpIndexPairZoneAllocatorMapMaskAndOr,
    RawHashMapOpIndexPairZoneAllocatorOpIndex,
    RawHashMapOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator,
    RawHashMapOpIndexPairZoneAllocatorValueType, RawHashMapPhiPhi, RawHashMapPhiValueNode, RawHashMapPooledPage,
    RawHashMapPooledVirtualMemory, RawHashMapRegallocLoopInfo, RawHashMapString, RawHashMapTraceDescriptor,
    RawHashMapU32PairZoneAllocator, RawHashMapValueNodeBasicBlock, RawHashMapValueNodeIsize,
    RawHashMapValueNodeValueNode, RawHashMapWrapperInfo,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;
#[cfg(feature = "v8")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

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
    pub base: T,
    pub _of: std::marker::PhantomData<(K, V, Hash, Eq, Allocator)>,
}

#[cfg(feature = "unittests")]
pub type FlatHashMapFn = flat_hash_map<
    FastTypeIdType,
    Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    Hash<FastTypeIdType>,
    equal_to<FastTypeIdType>,
    allocator<PairFastTypeIdType>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyFn>,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy> flat_hash_map<K, V, Hash, Eq, Allocator, T> {
    #[inline]
    pub unsafe fn new_move<const N: bool, U: Copy, W: Copy>(p1: *mut Self) -> Self
    where
        T: NewMove<N, U, W>,
    {
        Self { base: <T as NewMove<N, U, W>>::new_move(p1 as *mut T), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(this: *mut Self)
    where
        T: raw_hash_map::Destroy<N>,
    {
        <T as raw_hash_map::Destroy<N>>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        T: AssignMove,
    {
        <T as AssignMove>::assign_move(this as *mut T, p1 as *mut T);
        this
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapTraceDescriptor = flat_hash_map<
    *const HeapObjectHeader,
    TraceDescriptor,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    AllocatorHeapObjectHeaderPtrPairTraceDescriptor,
    RawHashMapTraceDescriptor,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapWrapperInfo = flat_hash_map<
    *const HeapObjectHeader,
    WrapperInfo,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    AllocatorHeapObjectHeaderPtrPairWrapperInfo,
    RawHashMapWrapperInfo,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryHeapObjectHeader = flat_hash_map<
    *const HeapObjectHeader,
    *mut HeapEntry,
    HashEqHash<*const HeapObjectHeader>,
    HashEqEq<*const HeapObjectHeader>,
    AllocatorHeapObjectHeaderPtrPairHeapEntry,
    RawHashMapHeapEntryHeapObjectHeader,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapNode = flat_hash_map<
    *const Node,
    *mut Node,
    HashEqHash<*const Node>,
    HashEqEq<*const Node>,
    AllocatorNodePtrPair,
    RawHashMapNode,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapI32AstRawString = flat_hash_map<
    *const AstRawString,
    i32,
    HashEqHash<*const AstRawString>,
    HashEqEq<*const AstRawString>,
    ZoneAllocatorAstRawStringPtrPairI32,
    RawHashMapAstRawString,
>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<
        K,
        V,
        Hash,
        Eq,
        ZoneAllocator<pair<K, V>>,
        raw_hash_map::raw_hash_map<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>,
    >
{
    #[inline]
    pub unsafe fn construct<const N: bool>(this: *mut Self, p1: usize, p2: Hash, p3: Eq, p4: ZoneAllocator<pair<K, V>>)
    where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<K, V>: Value_2<Hash, Eq, ZoneAllocator<pair<K, V>>>,
    {
        raw_hash_map::raw_hash_map::<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>::construct::<N>(
            this as *mut raw_hash_map::raw_hash_map<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>,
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
    ZoneAllocatorInstruction,
    RawHashMapInstruction,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapAllocateOp = flat_hash_map<
    *const AllocateOp,
    *const AllocateOp,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpAllocateOp,
    RawHashMapAllocateOpAllocateOp,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapU32AllocateOp = flat_hash_map<
    *const AllocateOp,
    u32,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
    ZoneAllocatorAllocateOpU32,
    RawHashMapAllocateOpU32,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockBasicBlock = flat_hash_map<
    *const BasicBlock,
    *const BasicBlock,
    HashEqHash<*const BasicBlock>,
    HashEqEq<*const BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock,
    RawHashMapBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapNodeInfo = flat_hash_map<
    *const NodeBase,
    MaglevGraphLabellerNodeInfo,
    HashEqHash<*const NodeBase>,
    HashEqEq<*const NodeBase>,
    AllocatorNodeBaseNodeInfo,
    RawHashMapNodeInfo,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeBasePage = flat_hash_map<
    *mut BasePage,
    isize,
    hash<*mut BasePage>,
    HashEqEq<*mut BasePage>,
    AllocatorBasePagePtrPairIsize,
    RawHashMapBasePage,
>;

pub type FlatHashMapI32I32 = flat_hash_map<i32, i32, Hash<i32>, equal_to<i32>, AllocatorI32PairI32, RawHashMapI32I32>;

impl<K: Copy, V: Copy>
    flat_hash_map<
        K,
        V,
        Hash<K>,
        equal_to<K>,
        allocator<pair<K, V>>,
        RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<K, V>>::destroy_2(
            this as *mut RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>,
        );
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
    pub unsafe fn new_2() -> Self {
        Self {
            base: RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<K, V>>::new::<true>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type FlatHashMapASTNode =
    flat_hash_map<i32, VectorASTNodePtrAllocator, Hash<i32>, equal_to<i32>, AllocatorI32PairASTNode, RawHashMapASTNode>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>>
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>>: P,
    {
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicy<K, V>>::destroy_3(
            this as *mut RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexSnapshotTableKeyDoublyThreadedList = flat_hash_map<
    i32,
    DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>,
    Hash<i32>,
    equal_to<i32>,
    ZoneAllocator<PairI32ConstOpIndex>,
    RawHashMapI32PairZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryI32 =
    flat_hash_map<i32, *mut HeapEntry, Hash<i32>, equal_to<i32>, AllocatorI32PairHeapEntry, RawHashMapHeapEntryI32>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets = flat_hash_map<
    i32,
    GapMoveTargets<Register>,
    Hash<i32>,
    equal_to<i32>,
    allocator<PairI32ConstGapMoveTargets>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyGapMoveTargets>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets_2 = flat_hash_map<
    i32,
    GapMoveTargetsRegister,
    Hash<i32>,
    equal_to<i32>,
    AllocatorI32PairGapMoveTargets,
    RawHashMapGapMoveTargets,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapGapMoveTargets_3 = flat_hash_map<
    i32,
    GapMoveTargets<XMMRegister>,
    Hash<i32>,
    equal_to<i32>,
    allocator<PairI32ConstGapMoveTargets_2>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyGapMoveTargets_2>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapI32DFAState = flat_hash_map<
    *mut DFAState,
    i32,
    HashEqHash<*mut DFAState>,
    HashEqEq<*mut DFAState>,
    AllocatorDFAState,
    RawHashMapI32DFAState,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapI32Regexp = flat_hash_map<
    *mut Regexp,
    i32,
    HashEqHash<*mut Regexp>,
    HashEqEq<*mut Regexp>,
    AllocatorRegexp,
    RawHashMapI32Regexp,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapStringView = flat_hash_map<
    *mut Scope,
    FlatHashSetStringView,
    HashEqHash<*mut Scope>,
    HashEqEq<*mut Scope>,
    AllocatorScopeStringView,
    RawHashMapStringView,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapStoreObservability = flat_hash_map<
    pair<OpIndex, i32>,
    SnapshotTableKeyMaybeRedundantStoresKeyData,
    HashOpIndex,
    EqualToOpIndex,
    ZoneAllocator<PairOpIndexPairConst>,
    RawHashMapOpIndexPairPairZoneAllocator,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapFnPair = flat_hash_map<
    basic_string<i8>,
    pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    StringHash,
    StringEq,
    allocator<PairStringBasicStringConstFn>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyFnPair>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapString = flat_hash_map<
    basic_string<i8>,
    basic_string<i8>,
    StringHash,
    StringEq,
    allocator<PairStringBasicStringConstStringBasicStringConst>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyString>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapMoveOnlyAny = flat_hash_map<
    basic_string<i8>,
    UniquePtrMoveOnlyAny,
    StringHash,
    StringEq,
    allocator<PairStringBasicStringConstMoveOnlyAny>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyMoveOnlyAny>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryString = flat_hash_map<
    basic_string<i8>,
    *mut HeapEntry,
    StringHash,
    StringEq,
    allocator<PairStringBasicStringConstHeapEntry>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyHeapEntry>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapBinding = flat_hash_map<
    basic_string_view<i8, CharTraitsI8>,
    *mut Binding,
    StringHash,
    StringEq,
    allocator<PairStringViewBasicStringViewConstBinding>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyBinding>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapU32U32 =
    flat_hash_map<u32, u32, Hash<u32>, equal_to<u32>, ZoneAllocatorU32PairU32, RawHashMapU32PairZoneAllocator>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy>
    flat_hash_map<
        K,
        V,
        Hash<K>,
        equal_to<K>,
        ZoneAllocator<pair<K, V>>,
        raw_hash_map::raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: P,
    {
        raw_hash_map::raw_hash_map::<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>::destroy_2(this as *mut raw_hash_map::raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>);
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryU32 =
    flat_hash_map<u32, *mut HeapEntry, Hash<u32>, equal_to<u32>, AllocatorU32PairHeapEntry, RawHashMapHeapEntryU32>;

#[cfg(feature = "v8")]
pub type FlatHashMapSnapshotTableSnapshotU32 = flat_hash_map<
    u32,
    SnapshotTableSnapshot<*mut ValueNode>,
    Hash<u32>,
    equal_to<u32>,
    allocator<PairU32ConstSnapshotTableSnapshot>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicySnapshotTableSnapshotU32>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapRegallocLoopInfo = flat_hash_map<
    u32,
    RegallocLoopInfo,
    Hash<u32>,
    equal_to<u32>,
    AllocatorU32PairRegallocLoopInfo,
    RawHashMapRegallocLoopInfo,
>;

pub type FlatHashMapI32Usize =
    flat_hash_map<usize, i32, Hash<usize>, equal_to<usize>, AllocatorUsizePairI32, RawHashMapI32Usize>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapNumber = flat_hash_map<
    usize,
    Handle<HeapNumber>,
    Hash<usize>,
    equal_to<usize>,
    allocator<PairUsizeConstHeapNumber>,
    RawHashMapFlatHashMapPolicy<FlatHashMapPolicyHeapNumber>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapSnapshotSourceScopeData = flat_hash_map<
    SnapshotScopeId,
    *mut SnapshotSourceScopeData,
    Hash<SnapshotScopeId>,
    equal_to<SnapshotScopeId>,
    AllocatorSnapshotScopeId,
    RawHashMapSnapshotSourceScopeData,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledVirtualMemory = flat_hash_map<
    *mut Isolate,
    VectorPooledVirtualMemory,
    HashEqHash<*mut Isolate>,
    HashEqEq<*mut Isolate>,
    AllocatorIsolatePtrPairPooledVirtualMemory,
    RawHashMapPooledVirtualMemory,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledPage = flat_hash_map<
    *mut Isolate,
    VectorPooledPage,
    HashEqHash<*mut Isolate>,
    HashEqEq<*mut Isolate>,
    AllocatorIsolatePtrPairPooledPage,
    RawHashMapPooledPage,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapTypedSlots = flat_hash_map<
    *mut MutablePage,
    UniquePtrTypedSlots,
    HashMutablePage,
    HashEqEq<*mut MutablePage>,
    AllocatorMutablePageTypedSlots,
    RawHashMapMutablePage,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapObject = flat_hash_map<
    TaggedHeapObject,
    SmallVector<TaggedHeapObject, 1>,
    ObjectHasher,
    KeyEqualSafe,
    allocator<PairHeapObjectTaggedConstHeapObject>,
    crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map,
>;

pub type FlatHashMapU32WasmCodePointer = flat_hash_map<
    WasmCodePointer,
    u32,
    Hash<WasmCodePointer>,
    equal_to<WasmCodePointer>,
    AllocatorWasmCodePointer,
    RawHashMapU32,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBlockPhis = flat_hash_map<
    *mut Block,
    BlockPhis,
    HashEqHash<*mut Block>,
    HashEqEq<*mut Block>,
    ZoneAllocatorBlockPtrPairBlockPhis,
    RawHashMapBlock,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapVariable = flat_hash_map<
    BlockIndex,
    optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
    ZoneAllocator<PairBlockIndex>,
    RawHashMapBlockIndex,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexSnapshotTableKey = flat_hash_map<
    MemoryAddress,
    SnapshotTableKeyKeyDataOpIndex,
    Hash<MemoryAddress>,
    equal_to<MemoryAddress>,
    ZoneAllocatorMemoryAddress,
    RawHashMapMemoryAddress,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapOpIndexZoneVector = flat_hash_map<
    OpIndex,
    ZoneVector<OpIndex>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstOpIndex>,
    RawHashMapOpIndexPairZoneAllocatorOpIndex,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBaseData = flat_hash_map<
    OpIndex,
    BaseData,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBaseData,
    RawHashMapOpIndexPairZoneAllocatorBaseData,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBlockIndex = flat_hash_map<
    OpIndex,
    BlockIndex,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairBlockIndex,
    RawHashMapOpIndexPairZoneAllocatorBlockIndex,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBool = flat_hash_map<
    OpIndex,
    SnapshotTableKey<bool, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstBool>,
    RawHashMapOpIndexPairZoneAllocatorBool,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapMapMaskAndOr = flat_hash_map<
    OpIndex,
    SnapshotTableKey<MapMaskAndOr, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstMapMaskAndOr>,
    RawHashMapOpIndexPairZoneAllocatorMapMaskAndOr,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueType = flat_hash_map<
    OpIndex,
    SnapshotTableKey<ValueType, NoKeyData>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<PairOpIndexConstValueType>,
    RawHashMapOpIndexPairZoneAllocatorValueType,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapStringEscapeAnalysisReducerDeduplicator = flat_hash_map<
    OpIndex,
    *mut StringEscapeAnalysisReducerDeduplicator,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator,
    RawHashMapOpIndexPairZoneAllocatorStringEscapeAnalysisReducerDeduplicator,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapElidedStringPart = flat_hash_map<
    V<String>,
    pair<ElidedStringPart, ElidedStringPart>,
    Hash<V<String>>,
    equal_to<V<String>>,
    ZoneAllocator<PairStringVConst>,
    RawHashMapString,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPhiPtrPairZoneVectorPtr = flat_hash_map<
    *mut BasicBlock,
    *mut ZoneVectorPhi,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockPhi,
    RawHashMapBasicBlockPhi,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapMaybeSnapshot = flat_hash_map<
    *mut BasicBlock,
    MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocator<PairBasicBlockPtr>,
    RawHashMapBasicBlockMaybeSnapshot,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockBasicBlock_2 = flat_hash_map<
    *mut BasicBlock,
    *mut BasicBlock,
    HashEqHash<*mut BasicBlock>,
    HashEqEq<*mut BasicBlock>,
    ZoneAllocatorBasicBlockBasicBlock_2,
    RawHashMapBasicBlockBasicBlock_2,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapRegister = flat_hash_map<
    *mut DeoptFrame,
    pair<bytecode_register::Register, i32>,
    HashEqHash<*mut DeoptFrame>,
    HashEqEq<*mut DeoptFrame>,
    ZoneAllocator<PairDeoptFramePtr>,
    RawHashMapDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockInlinedAllocation = flat_hash_map<
    *mut InlinedAllocation,
    *mut BasicBlock,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairBasicBlock,
    RawHashMapInlinedAllocationBasicBlock,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapCandidateStatus = flat_hash_map<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
    ZoneAllocatorInlinedAllocationPtrPairCandidateStatus,
    RawHashMapInlinedAllocationCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodePtrLoadTaggedField = flat_hash_map<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
    ZoneAllocatorLoadTaggedField,
    RawHashMapLoadTaggedField,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapSnapshotTableSnapshotNodeBase = flat_hash_map<
    *mut NodeBase,
    SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
    ZoneAllocator<PairNodeBasePtr>,
    RawHashMapNodeBase,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapKey = flat_hash_map<
    ObjectField,
    SnapshotTableKeyObjectField,
    Hash<ObjectField>,
    equal_to<ObjectField>,
    ZoneAllocatorObjectField,
    RawHashMapObjectField,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodePtrSnapshotTableKey = flat_hash_map<
    *mut Phi,
    SnapshotTableKey<*mut ValueNode, NoKeyData>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
    ZoneAllocator<PairPhiPtr>,
    RawHashMapPhiValueNode,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPhiPtr =
    flat_hash_map<*mut Phi, *mut Phi, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>, ZoneAllocatorPhi, RawHashMapPhiPhi>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeValueNode = flat_hash_map<
    *mut ValueNode,
    isize,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairIsize,
    RawHashMapValueNodeIsize,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockValueNode = flat_hash_map<
    *mut ValueNode,
    *mut BasicBlock,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairBasicBlock,
    RawHashMapValueNodeBasicBlock,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodePtrValueNode = flat_hash_map<
    *mut ValueNode,
    *mut ValueNode,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
    ZoneAllocatorValueNodePtrPairValueNode,
    RawHashMapValueNodeValueNode,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy, const N: bool, U: Copy, W: Copy>
    New<*mut flat_hash_map<K, V, Hash, Eq, Allocator, T>, N, U, W, (), false>
    for flat_hash_map<K, V, Hash, Eq, Allocator, T>
where
    T: NewMove<N, U, W>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { flat_hash_map::<K, V, Hash, Eq, Allocator, T>::new_move::<N, U, W>(p1) }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>>
where
    raw_hash_set<FlatHashMapPolicy<K, V>>: P,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        flat_hash_map::<K, V, Hash, Eq, allocator<pair<K, V>>, RawHashMapFlatHashMapPolicy<FlatHashMapPolicy<K, V>>>::destroy_3(this)
    }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy>
    modules_fuzztest::AssignMove<*mut flat_hash_map<K, V, Hash, Eq, Allocator, T>, (), ()>
    for flat_hash_map<K, V, Hash, Eq, Allocator, T>
where
    T: AssignMove,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        flat_hash_map::<K, V, Hash, Eq, Allocator, T>::assign_move(this, p1)
    }
}

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy, T: Copy> flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: raw_hash_map::New<false>,
    {
        Self { base: <T as raw_hash_map::New<false>>::new(), _of: std::marker::PhantomData }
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
    pub unsafe fn apply<T: Copy, U: Copy, V: Copy, W: Copy, F: Copy, Args0: Copy>(f: T, args: *mut pair<U, V>) -> W
    where
        T: DecomposePair<U, V, W, F, Args0>,
    {
        <T as DecomposePair<U, V, W, F, Args0>>::decompose_pair(f, args)
    }

    #[inline]
    pub unsafe fn apply_2<F: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: *mut F, args: *mut pair<T, U>) -> V
    where
        F: Call_2<*const T, *const T, U, V, T, W, X>,
    {
        decompose_pair::<F, T, U, V, W, X>(f, args)
    }

    #[inline]
    pub unsafe fn apply_emplace_decomposable<F: Copy, T: Copy, U: Copy, V: Copy, Args0: Copy, Args1: Copy>(
        f: *mut F,
        args: T,
        args_3: *mut U,
    ) -> pair<V, bool>
    where
        *mut F: DecomposePair_2<T, U, V, Args0, Args1>,
    {
        <*mut F as DecomposePair_2<T, U, V, Args0, Args1>>::decompose_pair(f, args, args_3)
    }

    #[inline]
    pub unsafe fn value<K: Copy, V: Copy>(kv: *mut pair<K, V>) -> *mut V { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_2<K: Copy, V: Copy>(kv: *const pair<K, V>) -> *const V { &raw const (*kv).second }
}

pub trait Apply<T, U, V, F, Args0>: Sized {
    unsafe fn apply(f: T, args: U) -> V;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, F: Copy, Args0: Copy> Apply<T, *mut pair<U, V>, W, F, Args0>
    for FlatHashMapPolicyBase
where
    T: DecomposePair<U, V, W, F, Args0>,
{
    #[inline(always)]
    unsafe fn apply(f: T, args: *mut pair<U, V>) -> W { FlatHashMapPolicyBase::apply::<T, U, V, W, F, Args0>(f, args) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy<K, V> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicyFn =
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyOpIndexSnapshotTableKeyDoublyThreadedList =
    FlatHashMapPolicy<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyGapMoveTargets = FlatHashMapPolicy<i32, GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyGapMoveTargets_2 = FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyStoreObservability =
    FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData>;

pub type FlatHashMapPolicyFnPair = FlatHashMapPolicy<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

pub type FlatHashMapPolicyString = FlatHashMapPolicy<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicyMoveOnlyAny = FlatHashMapPolicy<basic_string<i8>, UniquePtrMoveOnlyAny>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyHeapEntry = FlatHashMapPolicy<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "redline")]
pub type FlatHashMapPolicyBinding = FlatHashMapPolicy<basic_string_view<i8, CharTraitsI8>, *mut Binding>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicySnapshotTableSnapshotU32 = FlatHashMapPolicy<u32, SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyHeapNumber = FlatHashMapPolicy<usize, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyHeapObject = FlatHashMapPolicy<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyVariable =
    FlatHashMapPolicy<BlockIndex, optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyOpIndexZoneVector = FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyBool = FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyMapMaskAndOr = FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyValueType = FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyElidedStringPart = FlatHashMapPolicy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyMaybeSnapshot =
    FlatHashMapPolicy<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyRegister = FlatHashMapPolicy<*mut DeoptFrame, pair<bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicySnapshotTableSnapshotNodeBase =
    FlatHashMapPolicy<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyValueNode = FlatHashMapPolicy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

impl<K: Copy, V: Copy> FlatHashMapPolicy<K, V> {
    #[inline]
    pub unsafe fn construct<Allocator: Copy, T: Copy, U: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: T,
        args_4: *mut U,
    ) where
        map_slot_policy<K, V>: container_memory::Construct<Allocator, K, V, T, U, Args0, Args1>,
    {
        <map_slot_policy<K, V> as container_memory::Construct<Allocator, K, V, T, U, Args0, Args1>>::construct(
            alloc_, slot, args, args_4,
        );
    }

    #[inline]
    pub unsafe fn construct_2<Allocator: Copy, T: Copy, Args2: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<T>,
        args_5: *mut Args2,
    ) where
        map_slot_policy<K, V>: Construct_2<Allocator, K, V, T, Args2, tuple<T>>,
    {
        <map_slot_policy<K, V> as Construct_2<Allocator, K, V, T, Args2, tuple<T>>>::construct(
            alloc_, slot, args, args_4, args_5,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_tuple_pair_allocator(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const K>,
        args_5: *mut tuple_5,
    ) where
        V: scope::New,
    {
        map_slot_policy::<K, V>::construct_ptr_pair_allocator_ptr(alloc_, slot, args, args_4, args_5);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_zone_allocator_ptr<Args1: Copy, Args0: Copy>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut Args1,
    ) where
        allocator_traits<ZoneAllocator<pair<K, V>>>: memory::Construct<*mut ZoneAllocator<pair<K, V>>, pair<K, V>, K, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<K, V>>, pair<K, V>, K, *mut Args1, Args0, Args1>,
    {
        map_slot_policy::<K, V>::construct_ptr_map_slot_type_ptr_pair_zone_allocator_move::<Args1, Args0>(
            alloc_, slot, args, args_4,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_allocator_ptr<T: Copy>(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const T,
        args_4: *mut V,
    ) where
        allocator_traits<allocator<pair<K, V>>>: memory::Construct<allocator<pair<K, V>>, pair<K, V>, T, *mut V, *const T, V>
            + memory::Construct<allocator<pair<K, V>>, pair<K, V>, T, *mut V, *const T, V>,
    {
        map_slot_policy::<K, V>::construct_ptr_map_slot_type_ptr_pair_allocator_move_2::<T>(alloc_, slot, args, args_4);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy<Allocator: Copy>(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        map_slot_policy<K, V>: Destroy<Allocator, map_slot_type<K, V>>,
    {
        <map_slot_policy<K, V> as Destroy<Allocator, map_slot_type<K, V>>>::destroy(alloc_, slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_allocator_ptr(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::transfer_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer<Allocator: Copy, const N: bool>(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        map_slot_policy<K, V>: container_memory::Transfer<Allocator, K, V, N>,
    {
        <map_slot_policy<K, V> as container_memory::Transfer<Allocator, K, V, N>>::transfer(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        pair<K, V>: ConstructCopy<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<K, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        map_slot_policy::<K, V>::transfer_pair_zone_allocator_ptr(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_allocator_ptr_2<const N: usize, const M: usize>(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool>
    where
        pair<K, V>: ConstructCopy<*mut pair<K, V>, N, (), (), (), (), (), (), (), (), (), (), M>
            + ConstructCopy<*mut pair<K, V>, N, (), (), (), (), (), (), (), (), (), (), M>,
        V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        map_slot_policy::<K, V>::transfer::<N, M>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::transfer_pair_zone_allocator_ptr_2::<N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type<K, V>) -> *mut pair<K, V> { &raw mut (*slot).value }
}

impl<T: Copy, V: Copy> FlatHashMapPolicy<*const T, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_pair_allocator_ptr<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_4: *mut V,
    ) where
        *mut pair<*const T, V>:
            ConstructAt<*const T, *mut V, *mut *const T, Args1> + ConstructAt<*const T, *mut V, *mut *const T, Args1>,
    {
        map_slot_policy::<*const T, V>::construct_ptr_ptr_map_slot_type_ptr::<Args1>(alloc_, slot, args, args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr_pair_allocator_ptr(
        alloc_: *mut allocator<pair<*const T, V>>,
        new_slot: *mut map_slot_type<*const T, V>,
        old_slot: *mut map_slot_type<*const T, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*const T, V>::transfer_ptr_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }
}

impl<V: Copy> FlatHashMapPolicy<basic_string<i8>, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair_allocator_ptr(
        alloc_: *mut allocator<pair<basic_string<i8>, V>>,
        new_slot: *mut map_slot_type<basic_string<i8>, V>,
        old_slot: *mut map_slot_type<basic_string<i8>, V>,
    ) -> integral_constant<bool>
    where
        pair<basic_string<i8>, V>:
            ConstructCopy<*mut pair<basic_string<i8>, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        map_slot_policy::<basic_string<i8>, V>::transfer_string_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }
}

pub trait Construct<Allocator, T, U, V, W, Args1, Args2>: Sized {
    unsafe fn construct(alloc_: *mut Allocator, slot: *mut T, args: U, args_4: V, args_5: W);
}

impl<Allocator: Copy, K: Copy, V: Copy, T: Copy, Args2: Copy>
    Construct<Allocator, map_slot_type<K, V>, *const piecewise_construct_t, *mut tuple<T>, *mut Args2, tuple<T>, Args2>
    for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: Construct_2<Allocator, K, V, T, Args2, tuple<T>>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: *mut Allocator,
        slot: *mut map_slot_type<K, V>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<T>,
        args_5: *mut Args2,
    ) {
        FlatHashMapPolicy::<K, V>::construct_2::<Allocator, T, Args2>(alloc_, slot, args, args_4, args_5)
    }
}

pub trait Destroy<T, U>: Sized {
    unsafe fn destroy(alloc_: *mut T, slot: *mut U) -> integral_constant<bool>;
}

impl<Allocator: Copy, K: Copy, V: Copy> Destroy<Allocator, map_slot_type<K, V>> for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: Destroy<Allocator, map_slot_type<K, V>>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: *mut Allocator, slot: *mut map_slot_type<K, V>) -> integral_constant<bool> {
        FlatHashMapPolicy::<K, V>::destroy::<Allocator>(alloc_, slot)
    }
}

pub trait Transfer<Allocator, T, const N: bool>: Sized {
    unsafe fn transfer(alloc_: *mut Allocator, new_slot: *mut T, old_slot: *mut T) -> integral_constant<bool>;
}

impl<Allocator: Copy, K: Copy, V: Copy, const N: bool> Transfer<Allocator, map_slot_type<K, V>, N>
    for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: container_memory::Transfer<Allocator, K, V, N>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: *mut Allocator,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<K, V>::transfer::<Allocator, N>(alloc_, new_slot, old_slot)
    }
}

pub trait Element<T, U>: Sized {
    unsafe fn element(slot: *mut T) -> *mut U;
}

impl<K: Copy, V: Copy> Element<map_slot_type<K, V>, pair<K, V>> for FlatHashMapPolicy<K, V> {
    #[inline(always)]
    unsafe fn element(slot: *mut map_slot_type<K, V>) -> *mut pair<K, V> { FlatHashMapPolicy::<K, V>::element(slot) }
}
