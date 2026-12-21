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

use crate::lib::{memory, utility};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::{ConstructAtChunkSourceChunk, ConstructWithU1, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{New, NewMove};
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::Element;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, CallAstRawString, CallWithHeapObjectHeaderConst, CallWithLhsStringView, EqualElement, HashElement, HashKey,
    decompose_pair_emplace_decomposable_3, decompose_pair_equal_element_pair_ref, decompose_pair_hash_element,
    map_slot_policy, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    Apply, CommonFields, CreateDefault, EmplaceDecomposable, EqualTo, FindOrPrepareInsertSmall,
    FindOrPrepareInsertSmallI32, POf, RawHashSetHash, RawHashSetIteratorZoneAllocator, ToSlot, Value, Value_2,
    raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeed_2};
use rt::{Place as _, Ptr, Text as _};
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
use crate::lib::memory::{AllocatorHeapObjectTagged, AllocatorPhi};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalVariable;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairBasicBlock, PairIsolatePtrPooledPage, PairIsolatePtrPooledVirtualMemory, PairMutablePage, PairStringV,
    PairValueNodePairConst,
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
use crate::src::compiler::backend::instruction_selector::InstructionSelectorSum;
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
use crate::src::handles::handles::Handle_2;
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
    decompose_pair_emplace_decomposable_2, decompose_pair_emplace_decomposable_4, decompose_pair_ptrrtcvoid,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetAllocateOp, RawHashSetBaseData, RawHashSetBasePage, RawHashSetBasicBlockBasicBlockFlatHashMapPolicy,
    RawHashSetBasicBlockInlinedAllocation, RawHashSetBasicBlockValueNode, RawHashSetBasicBlockZoneVector,
    RawHashSetBlockIndex, RawHashSetBlockPhis, RawHashSetBool, RawHashSetCandidateStatus, RawHashSetElidedStringPart,
    RawHashSetHeapObject, RawHashSetI32, RawHashSetInstructionSelectorSum, RawHashSetIsize, RawHashSetKey,
    RawHashSetMapMaskAndOr, RawHashSetMaybeSnapshot, RawHashSetOpIndexDoublyThreadedList,
    RawHashSetOpIndexSnapshotTableKey, RawHashSetOpIndexZoneVector, RawHashSetPhi, RawHashSetPhiFlatHashMapPolicy,
    RawHashSetPhiPair, RawHashSetRegister, RawHashSetSnapshotTableSnapshot, RawHashSetSourcePosition,
    RawHashSetStoreObservability, RawHashSetStringEscapeAnalysisReducerDeduplicator, RawHashSetU32AllocateOp,
    RawHashSetU32U32FlatHashMapPolicy, RawHashSetValueNodeLoadTaggedField, RawHashSetValueNodeSnapshotTableKey,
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

rt::derives!([K: Copy, V: Copy, Hash: Copy, Eq: Copy, Allocator: Copy, T: Copy] flat_hash_map<K, V, Hash, Eq, Allocator, T>, base: raw_hash_map<T>);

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
    pub unsafe fn new_move<const N: bool, U: Copy, W: Copy, X: Copy>(other: Ptr<Self>) -> Self
    where
        T: NewMove<N, U, W, X, false>,
    {
        Self { base: raw_hash_map::<T>::new_move::<N, U, W, X>(other.cast()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(&self)
    where
        raw_hash_map<T>: Destroy<N>,
    {
        <raw_hash_map<T> as Destroy<N>>::destroy(self);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        raw_hash_map<T>: AssignMove,
    {
        <raw_hash_map<T> as AssignMove>::assign_move(self, other.cast());
        self.p()
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapTraceDescriptor = flat_hash_map<
    Ptr<HeapObjectHeader>,
    TraceDescriptor,
    HashEqHash<Ptr<HeapObjectHeader>>,
    HashEqEq<Ptr<HeapObjectHeader>>,
    allocator<pair<Ptr<HeapObjectHeader>, TraceDescriptor>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapWrapperInfo = flat_hash_map<
    Ptr<HeapObjectHeader>,
    WrapperInfo,
    HashEqHash<Ptr<HeapObjectHeader>>,
    HashEqEq<Ptr<HeapObjectHeader>>,
    allocator<pair<Ptr<HeapObjectHeader>, WrapperInfo>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryHeapObjectHeader = flat_hash_map<
    Ptr<HeapObjectHeader>,
    Ptr<HeapEntry>,
    HashEqHash<Ptr<HeapObjectHeader>>,
    HashEqEq<Ptr<HeapObjectHeader>>,
    allocator<pair<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapNode = flat_hash_map<
    Ptr<Node>,
    Ptr<Node>,
    HashEqHash<Ptr<Node>>,
    HashEqEq<Ptr<Node>>,
    allocator<pair<Ptr<Node>, Ptr<Node>>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapI32AstRawString = flat_hash_map<
    Ptr<AstRawString>,
    i32,
    HashEqHash<Ptr<AstRawString>>,
    HashEqEq<Ptr<AstRawString>>,
    ZoneAllocator<pair<Ptr<AstRawString>, i32>>,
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
    pub unsafe fn construct<const N: bool>(&self, p1: usize, p2: Hash, p3: Eq, p4: ZoneAllocator<pair<K, V>>)
    where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<K, V>: Value_2<Hash, Eq, ZoneAllocator<pair<K, V>>>,
    {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<K, V>, Hash, Eq, ZoneAllocator<pair<K, V>>>>::construct::<N>(
            self, p1, p2, p3, p4,
        );
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapSourcePosition = flat_hash_map<
    Ptr<Instruction>,
    SourcePosition,
    HashEqHash<Ptr<Instruction>>,
    HashEqEq<Ptr<Instruction>>,
    ZoneAllocator<pair<Ptr<Instruction>, SourcePosition>>,
    RawHashSetSourcePosition,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapAllocateOp = flat_hash_map<
    Ptr<AllocateOp>,
    Ptr<AllocateOp>,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, Ptr<AllocateOp>>>,
    RawHashSetAllocateOp,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapU32AllocateOp = flat_hash_map<
    Ptr<AllocateOp>,
    u32,
    HashEqHash<Ptr<AllocateOp>>,
    HashEqEq<Ptr<AllocateOp>>,
    ZoneAllocator<pair<Ptr<AllocateOp>, u32>>,
    RawHashSetU32AllocateOp,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockBasicBlock = flat_hash_map<
    Ptr<BasicBlock>,
    Ptr<BasicBlock>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
    RawHashSetBasicBlockBasicBlockFlatHashMapPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapNodeInfo = flat_hash_map<
    Ptr<NodeBase>,
    MaglevGraphLabellerNodeInfo,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
    allocator<pair<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeBasePage = flat_hash_map<
    Ptr<BasePage>,
    isize,
    hash<Ptr<BasePage>>,
    HashEqEq<Ptr<BasePage>>,
    allocator<pair<Ptr<BasePage>, isize>>,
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
    pub unsafe fn destroy_3(&self) { raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<K, V>>>::destroy_3(self); }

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
    vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>,
    Hash<i32>,
    equal_to<i32>,
    allocator<PairI32ConstASTNode>,
    raw_hash_set_2<FlatHashMapPolicyASTNode>,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, raw_hash_set_2<FlatHashMapPolicy<K, V>>>
{
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set_2<FlatHashMapPolicy<K, V>>: POf,
    {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<K, V>>>::destroy_2(self);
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
    Ptr<HeapEntry>,
    Hash<i32>,
    equal_to<i32>,
    allocator<pair<i32, Ptr<HeapEntry>>>,
    raw_hash_set_2<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>,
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
    Ptr<DFAState>,
    i32,
    HashEqHash<Ptr<DFAState>>,
    HashEqEq<Ptr<DFAState>>,
    allocator<pair<Ptr<DFAState>, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<DFAState>, i32>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapI32Regexp = flat_hash_map<
    Ptr<Regexp>,
    i32,
    HashEqHash<Ptr<Regexp>>,
    HashEqEq<Ptr<Regexp>>,
    allocator<pair<Ptr<Regexp>, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Regexp>, i32>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapStringView = flat_hash_map<
    Ptr<Scope>,
    FlatHashSetStringView,
    HashEqHash<Ptr<Scope>>,
    HashEqEq<Ptr<Scope>>,
    allocator<pair<Ptr<Scope>, FlatHashSetStringView>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>,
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

#[cfg(feature = "v8")]
pub type FlatHashMapPhiPair = flat_hash_map<
    pair<Ptr<Phi>, Ptr<BasicBlock>>,
    Ptr<Phi>,
    Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>,
    equal_to<pair<Ptr<Phi>, Ptr<BasicBlock>>>,
    AllocatorPhi,
    RawHashSetPhi,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockZoneVector = flat_hash_map<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    ZoneVector<Ptr<BasicBlock>>,
    Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    ZoneAllocator<PairValueNodePairConst>,
    RawHashSetBasicBlockZoneVector,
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
    Ptr<HeapEntry>,
    StringHash,
    StringEq,
    allocator<pair<string, Ptr<HeapEntry>>>,
    raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>>,
>;

#[cfg(feature = "redline")]
pub type FlatHashMapBinding = flat_hash_map<
    string_view,
    Ptr<Binding>,
    StringHash,
    StringEq,
    allocator<pair<string_view, Ptr<Binding>>>,
    raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>>,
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
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: POf,
    {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: POf,
    {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>>::destroy_3(self);
    }
}

#[cfg(feature = "v8")]
pub type FlatHashMapHeapEntryU32 = flat_hash_map<
    u32,
    Ptr<HeapEntry>,
    Hash<u32>,
    equal_to<u32>,
    allocator<pair<u32, Ptr<HeapEntry>>>,
    raw_hash_set_2<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>,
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
    Handle_2<HeapNumber>,
    Hash<usize>,
    equal_to<usize>,
    allocator<pair<usize, Handle_2<HeapNumber>>>,
    raw_hash_set_2<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>,
>;

#[cfg(feature = "unittests")]
pub type FlatHashMapSnapshotSourceScopeData = flat_hash_map<
    SnapshotScopeId,
    Ptr<SnapshotSourceScopeData>,
    Hash<SnapshotScopeId>,
    equal_to<SnapshotScopeId>,
    allocator<pair<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>,
    raw_hash_set_2<FlatHashMapPolicy<SnapshotScopeId, Ptr<SnapshotSourceScopeData>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledVirtualMemory = flat_hash_map<
    Ptr<Isolate>,
    vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
    HashEqHash<Ptr<Isolate>>,
    HashEqEq<Ptr<Isolate>>,
    allocator<PairIsolatePtrPooledVirtualMemory>,
    raw_hash_set_2<FlatHashMapPolicyPooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPooledPage = flat_hash_map<
    Ptr<Isolate>,
    vector<PooledPage, allocator<PooledPage>>,
    HashEqHash<Ptr<Isolate>>,
    HashEqEq<Ptr<Isolate>>,
    allocator<PairIsolatePtrPooledPage>,
    raw_hash_set_2<FlatHashMapPolicyPooledPage>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapTypedSlots = flat_hash_map<
    Ptr<MutablePage>,
    unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    HashMutablePage,
    HashEqEq<Ptr<MutablePage>>,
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
    Ptr<Block>,
    BlockPhis,
    HashEqHash<Ptr<Block>>,
    HashEqEq<Ptr<Block>>,
    ZoneAllocator<pair<Ptr<Block>, BlockPhis>>,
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
pub type FlatHashMapInstructionSelectorSum = flat_hash_map<
    OpIndex,
    InstructionSelectorSum,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, InstructionSelectorSum>>,
    RawHashSetInstructionSelectorSum,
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
    Ptr<StringEscapeAnalysisReducerDeduplicator>,
    Hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<pair<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>>>,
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
pub type FlatHashMapPhiPair_2 = flat_hash_map<
    Ptr<BasicBlock>,
    Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocator<PairBasicBlock>,
    RawHashSetPhiPair,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapMaybeSnapshot = flat_hash_map<
    Ptr<BasicBlock>,
    MaybeSnapshot<Ptr<ValueNode>, ObjectField>,
    HashEqHash<Ptr<BasicBlock>>,
    HashEqEq<Ptr<BasicBlock>>,
    ZoneAllocatorBasicBlock,
    RawHashSetMaybeSnapshot,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapRegister = flat_hash_map<
    Ptr<DeoptFrame>,
    pair<bytecode_register::Register, i32>,
    HashEqHash<Ptr<DeoptFrame>>,
    HashEqEq<Ptr<DeoptFrame>>,
    ZoneAllocatorDeoptFrame,
    RawHashSetRegister,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockInlinedAllocation = flat_hash_map<
    Ptr<InlinedAllocation>,
    Ptr<BasicBlock>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, Ptr<BasicBlock>>>,
    RawHashSetBasicBlockInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapCandidateStatus = flat_hash_map<
    Ptr<InlinedAllocation>,
    CandidateStatus,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, CandidateStatus>>,
    RawHashSetCandidateStatus,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeLoadTaggedField = flat_hash_map<
    Ptr<LoadTaggedField>,
    Ptr<ValueNode>,
    HashEqHash<Ptr<LoadTaggedField>>,
    HashEqEq<Ptr<LoadTaggedField>>,
    ZoneAllocator<pair<Ptr<LoadTaggedField>, Ptr<ValueNode>>>,
    RawHashSetValueNodeLoadTaggedField,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapSnapshotTableSnapshot = flat_hash_map<
    Ptr<NodeBase>,
    SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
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
pub type FlatHashMapI32Phi = flat_hash_map<
    Ptr<Phi>,
    i32,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    allocator<pair<Ptr<Phi>, i32>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, i32>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeSnapshotTableKey = flat_hash_map<
    Ptr<Phi>,
    SnapshotTableKey<Ptr<ValueNode>, NoKeyData>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocatorPhi,
    RawHashSetValueNodeSnapshotTableKey,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapPhi = flat_hash_map<
    Ptr<Phi>,
    Ptr<Phi>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    ZoneAllocator<pair<Ptr<Phi>, Ptr<Phi>>>,
    RawHashSetPhiFlatHashMapPolicy,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodePhi = flat_hash_map<
    Ptr<Phi>,
    Ptr<ValueNode>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
    allocator<pair<Ptr<Phi>, Ptr<ValueNode>>>,
    raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapIsizeValueNode = flat_hash_map<
    Ptr<ValueNode>,
    isize,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, isize>>,
    RawHashSetIsize,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapBasicBlockValueNode = flat_hash_map<
    Ptr<ValueNode>,
    Ptr<BasicBlock>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<BasicBlock>>>,
    RawHashSetBasicBlockValueNode,
>;

#[cfg(feature = "v8")]
pub type FlatHashMapValueNodeValueNode = flat_hash_map<
    Ptr<ValueNode>,
    Ptr<ValueNode>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
    ZoneAllocator<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    RawHashSetValueNodeValueNodeFlatHashMapPolicy,
>;

pub trait Destroy<const N: u32>: Sized {
    unsafe fn destroy(&self);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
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
        args: Ptr<pair<U, V>>,
    ) -> W
    where
        T: DecomposePair<U, V, W, F, Args0, X>,
    {
        <T as DecomposePair<U, V, W, F, Args0, X>>::decompose_pair(f, args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_ptrrtcvoid<T: Copy>(
        f: Ptr<EqualElement<Ptr<rt::c_void>, HashEqEq<Ptr<Isolate>>>>,
        args: Ptr<pair<Ptr<Isolate>, vector<T, allocator<T>>>>,
    ) -> bool {
        decompose_pair_ptrrtcvoid(f, args)
    }

    #[inline]
    pub unsafe fn apply_equal_element<T: Copy, U: Copy, V: Copy>(f: EqualElement<T, U>, args: Ptr<pair<T, V>>) -> bool
    where
        EqualElement<T, U>: CallWithLhsStringView<T, V, Ptr<T>, Ptr<V>>,
    {
        decompose_pair_equal_element_pair_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_hash_element<T: Copy, U: Copy, V: Copy>(
        f: Ptr<HashElement<T, true, 0>>,
        args: Ptr<pair<U, V>>,
    ) -> usize
    where
        HashElement<T, true, 0>: CallWithHeapObjectHeaderConst<Ptr<U>, U, V, Ptr<U>, Ptr<V>>,
    {
        decompose_pair_hash_element(f, args)
    }

    #[inline]
    pub unsafe fn apply_2<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        f: Ptr<EmplaceDecomposable<T>>,
        args: Ptr<U>,
        args_2: Ptr<V>,
    ) -> pair<W, bool>
    where
        EmplaceDecomposable<T>: CallAstRawString<U, V, W, Args0, Args1, X>,
    {
        decompose_pair_emplace_decomposable_3::<Args0, Args1, _, _, _, _, X>(f, args, args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_3<Args1: Copy, T: Copy, U: Copy>(
        f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>>>,
        args: Ptr<Ptr<T>>,
        args_2: Ptr<U>,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<Ptr<T>, U>, map_slot_type<Ptr<T>, U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<Ptr<T>, U>>: FindOrPrepareInsertSmallI32<Ptr<T>, map_slot_type<Ptr<T>, U>>
            + EqualTo<Ptr<T>, map_slot_type<Ptr<T>, U>, Ptr<T>>,
        HashEqHash<Ptr<T>>: HashWithSeed_2<T, Ptr<T>>,
        FlatHashMapPolicy<Ptr<T>, U>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
                HashKey<HashEqHash<Ptr<T>>, Ptr<T>, true, 0>,
            >,
        pair<Ptr<T>, U>:
            iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Args1> + iterator::New<Ptr<T>, Ptr<U>, Ptr<Ptr<T>>, Args1>,
    {
        decompose_pair_emplace_decomposable_4::<Args1, _, _>(f, args, args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn apply_emplace_decomposable_pair<T: Copy, U: Copy>(
        f: Ptr<
            EmplaceDecomposable<raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>>,
        >,
        args: Ptr<pair<T, U>>,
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
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>> + ToSlot<map_slot_type<T, U>>,
        HashElement<Hash<T>, true, 0>: Call<T, T>,
        FlatHashMapPolicy<T, U>: Value_2<Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        pair<T, U>: ConstructWithU1<T, U, T, U> + ConstructWithU1<T, U, T, U>,
        hash_policy_traits<FlatHashMapPolicy<T, U>>: Apply<
                Ptr<EqualElement<T, equal_to<T>>>,
                pair<T, U>,
                bool,
                EqualElement<T, equal_to<T>>,
                Ptr<pair<T, U>>,
                (),
            >,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<HashKey<Hash<T>, T, true, 0>, HashKey<Hash<T>, T, true, 0>>,
    {
        decompose_pair_emplace_decomposable_2(f, args)
    }

    #[inline]
    pub unsafe fn value_mut<K: Copy, V: Copy>(kv: Ptr<pair<K, V>>) -> Ptr<V> { kv.second.p() }

    #[inline]
    pub unsafe fn value<K: Copy, V: Copy>(kv: Ptr<pair<K, V>>) -> Ptr<V> { kv.second.p() }
}

pub trait DecomposePair<T, U, V, F, Pair, W>: Sized {
    unsafe fn decompose_pair(f: Self, p: Ptr<pair<T, U>>) -> V;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, F: Copy, Args0: Copy, X: Copy>
    crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::Apply<T, pair<U, V>, W, F, Args0, X>
    for FlatHashMapPolicyBase
where
    T: DecomposePair<U, V, W, F, Args0, X>,
{
    #[inline(always)]
    unsafe fn apply(f: T, args: Ptr<pair<U, V>>) -> W {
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
pub type FlatHashMapPolicyASTNode = FlatHashMapPolicy<i32, vector<Ptr<ASTNode>, allocator<Ptr<ASTNode>>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyBasicBlock =
    FlatHashMapPolicy<pair<Ptr<ValueNode>, Ptr<ValueNode>>, ZoneVector<Ptr<BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicyMoveOnlyAny = FlatHashMapPolicy<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPooledVirtualMemory =
    FlatHashMapPolicy<Ptr<Isolate>, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPooledPage = FlatHashMapPolicy<Ptr<Isolate>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyTypedSlots =
    FlatHashMapPolicy<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyElidedStringPart = FlatHashMapPolicy<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type FlatHashMapPolicyPhi = FlatHashMapPolicy<Ptr<BasicBlock>, Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>>;

impl<K: Copy, V: Copy> FlatHashMapPolicy<K, V> {
    #[inline]
    pub unsafe fn construct<Allocator: Copy, Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        alloc_: Ptr<Allocator>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) where
        map_slot_policy<K, V>: Construct<Allocator, K, V, T, U, Args0, Args1>,
    {
        <map_slot_policy<K, V> as Construct<Allocator, K, V, T, U, Args0, Args1>>::construct(
            alloc_, slot, args, args_2,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_allocator<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) where
        pair<K, V>: iterator::New<T, Ptr<U>, Args0, Args1> + iterator::New<T, Ptr<U>, Args0, Args1>,
    {
        map_slot_policy::<K, V>::construct_ptr_allocator_2::<Args0, Args1, T, U>(alloc_, slot, args, args_2);
    }

    #[inline]
    pub unsafe fn construct_2<Allocator: Copy, Args2: Copy, T: Copy>(
        alloc_: Ptr<Allocator>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<Args2>,
    ) where
        map_slot_policy<K, V>: ConstructAllocateOp<Allocator, K, V, T, Args2, tuple_1<Ptr<T>>>,
    {
        <map_slot_policy<K, V> as ConstructAllocateOp<Allocator, K, V, T, Args2, tuple_1<Ptr<T>>>>::construct(
            alloc_, slot, args, args_2, args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_zone_allocator<Args0: Copy>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<K>,
        args_2: Ptr<V>,
    ) where
        pair<K, V>: ConstructWithU1<K, V, Args0, V> + ConstructWithU1<K, V, Args0, V>,
    {
        map_slot_policy::<K, V>::construct_ptr_zone_allocator_move::<Args0>(alloc_, slot, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_tuple(
        alloc_: Ptr<allocator<pair<K, V>>>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<K>>>,
        args_3: Ptr<tuple_0>,
    ) where
        pair<K, V>: utility::Construct<K, Ptr<K>> + utility::Construct<K, Ptr<K>>,
    {
        map_slot_policy::<K, V>::construct_ptr(alloc_, slot, args, args_2, args_3);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy<Allocator: Copy>(alloc_: Ptr<Allocator>, slot: Ptr<map_slot_type<K, V>>) -> false_type
    where
        map_slot_policy<K, V>: DestroyWithAlloc<Allocator, map_slot_type<K, V>>,
    {
        <map_slot_policy<K, V> as DestroyWithAlloc<Allocator, map_slot_type<K, V>>>::destroy(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer<Allocator: Copy, const N: bool>(
        alloc_: Ptr<Allocator>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        map_slot_policy<K, V>: Transfer<Allocator, K, V, N>,
    {
        <map_slot_policy<K, V> as Transfer<Allocator, K, V, N>>::transfer(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_allocator<const N: bool>(
        alloc_: Ptr<allocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>,
    {
        map_slot_policy::<K, V>::transfer_allocator_2::<N>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr<T: Copy, const N: usize, const M: usize>(
        alloc_: Ptr<allocator<T>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, N, M, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, N, M, false>,
        pair<K, V>: memory::Destroy + memory::Destroy,
    {
        map_slot_policy::<K, V>::transfer::<T, N, M>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_zone_allocator<const N: bool>(
        alloc_: Ptr<ZoneAllocator<pair<K, V>>>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type
    where
        Ptr<pair<K, V>>: ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<K, V>>, pair<K, V>, 0, 0, false>,
    {
        map_slot_policy::<K, V>::transfer_zone_allocator::<N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn element(slot: Ptr<map_slot_type<K, V>>) -> Ptr<pair<K, V>> { slot.value.p() }
}

impl<V: Copy> FlatHashMapPolicy<string, V> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair(
        alloc_: Ptr<allocator<pair<string, V>>>,
        new_slot: Ptr<map_slot_type<string, V>>,
        old_slot: Ptr<map_slot_type<string, V>>,
    ) -> false_type
    where
        Ptr<pair<string, V>>: ConstructAtChunkSourceChunk<Ptr<pair<string, V>>, pair<string, V>, 0, 0, false>,
        pair<string, V>: memory::Destroy + memory::Destroy,
    {
        map_slot_policy::<string, V>::transfer_string_pair(alloc_, new_slot, old_slot)
    }
}

pub trait Construct<Allocator, K, V, T, U, Args0, Args1>: Sized {
    unsafe fn construct(alloc_: Ptr<Allocator>, slot: Ptr<map_slot_type<K, V>>, args: Ptr<T>, args_2: Ptr<U>);
}

pub trait ConstructAllocateOp<Allocator, K, V, T, Args2, Args1>: Sized {
    unsafe fn construct(
        alloc_: Ptr<Allocator>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<Args1>,
        args_3: Ptr<Args2>,
    );
}

impl<Allocator: Copy, K: Copy, V: Copy, T: Copy, Args2: Copy>
    common_policy_traits::ConstructAllocateOp<
        Allocator,
        map_slot_type<K, V>,
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<T>>>,
        Ptr<Args2>,
        tuple_1<Ptr<T>>,
        Args2,
    > for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: ConstructAllocateOp<Allocator, K, V, T, Args2, tuple_1<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn construct(
        alloc_: Ptr<Allocator>,
        slot: Ptr<map_slot_type<K, V>>,
        args: Ptr<piecewise_construct_t>,
        args_2: Ptr<tuple_1<Ptr<T>>>,
        args_3: Ptr<Args2>,
    ) {
        FlatHashMapPolicy::<K, V>::construct_2::<Allocator, Args2, T>(alloc_, slot, args, args_2, args_3)
    }
}

pub trait DestroyWithAlloc<T, U>: Sized {
    unsafe fn destroy(alloc_: Ptr<T>, slot: Ptr<U>) -> false_type;
}

impl<Allocator: Copy, K: Copy, V: Copy> DestroyWithAlloc<Allocator, map_slot_type<K, V>> for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: DestroyWithAlloc<Allocator, map_slot_type<K, V>>,
{
    #[inline(always)]
    unsafe fn destroy(alloc_: Ptr<Allocator>, slot: Ptr<map_slot_type<K, V>>) -> false_type {
        FlatHashMapPolicy::<K, V>::destroy::<Allocator>(alloc_, slot)
    }
}

pub trait Transfer<Allocator, K, V, const N: bool>: Sized {
    unsafe fn transfer(
        alloc_: Ptr<Allocator>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type;
}

impl<Allocator: Copy, K: Copy, V: Copy, const N: bool> common_policy_traits::Transfer<Allocator, map_slot_type<K, V>, N>
    for FlatHashMapPolicy<K, V>
where
    map_slot_policy<K, V>: Transfer<Allocator, K, V, N>,
{
    #[inline(always)]
    unsafe fn transfer(
        alloc_: Ptr<Allocator>,
        new_slot: Ptr<map_slot_type<K, V>>,
        old_slot: Ptr<map_slot_type<K, V>>,
    ) -> false_type {
        FlatHashMapPolicy::<K, V>::transfer::<Allocator, N>(alloc_, new_slot, old_slot)
    }
}

impl<K: Copy, V: Copy> Element<map_slot_type<K, V>, pair<K, V>> for FlatHashMapPolicy<K, V> {
    #[inline(always)]
    unsafe fn element(slot: Ptr<map_slot_type<K, V>>) -> Ptr<pair<K, V>> { FlatHashMapPolicy::<K, V>::element(slot) }
}
