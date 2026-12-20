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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::absl::functional::function_ref::{FunctionRef_4, New};
use crate::lib::string::basic_string;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType};
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{Apply, FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, Call_2, Call_3, DecomposePair_2, HashElement, HashKey,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, RawHashSetEmplaceDecomposable, Value, raw_hash_set, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorASTNodePtrAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmall_2;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrTypedSlots;
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorPooledPage, VectorPooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyObjectField};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargetsRegister;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVectorPhi;

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type HashPolicyTraitsTraceDescriptor =
    hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsWrapperInfo = hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsHeapEntryHeapObjectHeader =
    hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type HashPolicyTraitsNode = hash_policy_traits<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsI32AstRawString = hash_policy_traits<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsSourcePosition = hash_policy_traits<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsAllocateOp = hash_policy_traits<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsU32AllocateOp = hash_policy_traits<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBasicBlockBasicBlock =
    hash_policy_traits<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsNodeInfo = hash_policy_traits<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsIsizeBasePage = hash_policy_traits<FlatHashMapPolicy<*mut BasePage, isize>>;

pub type HashPolicyTraitsI32I32 = hash_policy_traits<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsASTNode = hash_policy_traits<FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsHeapEntryI32 = hash_policy_traits<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsGapMoveTargets = hash_policy_traits<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsI32DFAState = hash_policy_traits<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsI32Regexp = hash_policy_traits<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type HashPolicyTraitsStringView = hash_policy_traits<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>;

pub type HashPolicyTraitsU32U32 = hash_policy_traits<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsHeapEntryU32 = hash_policy_traits<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsRegallocLoopInfo = hash_policy_traits<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

pub type HashPolicyTraitsI32Usize = hash_policy_traits<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsSnapshotSourceScopeData =
    hash_policy_traits<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsPooledVirtualMemory =
    hash_policy_traits<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsPooledPage = hash_policy_traits<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsTypedSlots = hash_policy_traits<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>>;

pub type HashPolicyTraitsU32WasmCodePointer = hash_policy_traits<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBlockPhis = hash_policy_traits<FlatHashMapPolicy<*mut Block, BlockPhis>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsOpIndex = hash_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBaseData = hash_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBlockIndex = hash_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsStringEscapeAnalysisReducerDeduplicator =
    hash_policy_traits<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsPhiPtrPairZoneVectorPtr =
    hash_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBasicBlockBasicBlock_2 =
    hash_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBasicBlockInlinedAllocation =
    hash_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsCandidateStatus =
    hash_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsValueNodeLoadTaggedField =
    hash_policy_traits<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsKey = hash_policy_traits<FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsPhiPtr = hash_policy_traits<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsIsizeValueNode = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsBasicBlockValueNode = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsValueNodeValueNode = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsI32Vector = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsU8 = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type HashPolicyTraitsU16 = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>>;

pub type HashPolicyTraitsI8 = hash_policy_traits<FlatHashSetPolicy<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsString = hash_policy_traits<FlatHashSetPolicy<Tagged<String>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsJSObject = hash_policy_traits<FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>>;

#[cfg(feature = "v8")]
pub type HashPolicyTraitsNone = hash_policy_traits<FlatHashSetPolicy<V<None_>>>;

impl<Policy: Copy> hash_policy_traits<Policy> {
    /// Provides generalized access to the key for elements, both for elements in
    /// the table and for elements that have not yet been inserted (or even
    /// constructed).  We would like an API that allows us to say: `key(args...)`
    /// but we cannot do that for all cases, so we use this more general API that
    /// can be used for many things, including the following:
    ///
    ///   - Given an element in a table, get its key.
    ///   - Given an element initializer, get its key.
    ///   - Given `emplace()` arguments, get the element key.
    ///
    /// Implementations of this must adhere to a very strict technical
    /// specification around aliasing and consuming arguments:
    ///
    /// Let `value_type` be the result type of `element()` without ref- and
    /// cv-qualifiers. The first argument is a functor, the rest are constructor
    /// arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    /// `k` is the element key, and `xs...` are the new constructor arguments for
    /// `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    /// `ts...`. The key won't be touched once `xs...` are used to construct an
    /// element; `ts...` won't be touched at all, which allows `apply()` to consume
    /// any rvalues among them.
    ///
    /// If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    /// trigger a hard compile error unless it originates from `f`. In other words,
    /// `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    /// constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    ///
    /// If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    /// `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply<T: Copy, U: Copy, V: Copy, W: Copy, F: Copy, Ts0: Copy>(f: T, ts: U) -> V
    where
        W: Apply<T, U, V, F, Ts0>,
    {
        <W as Apply<T, U, V, F, Ts0>>::apply(f, ts)
    }
}

impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn apply_emplace_decomposable<F: Copy, V: Copy, W: Copy, X: Copy, Ts0: Copy, Ts1: Copy>(
        f: *mut F,
        ts: V,
        ts_3: *mut W,
    ) -> pair<X, bool>
    where
        *mut F: DecomposePair_2<V, W, X, Ts0, Ts1>,
    {
        FlatHashMapPolicyBase::apply_emplace_decomposable::<F, V, W, X, Ts0, Ts1>(f, ts, ts_3)
    }

    #[inline]
    pub unsafe fn apply_flat_hash_map_policy<F: Copy, V: Copy, W: Copy, X: Copy>(f: *mut F, ts: *mut pair<T, U>) -> V
    where
        F: Call_2<*const T, *const T, U, V, T, W, X>,
    {
        FlatHashMapPolicyBase::apply_2::<F, T, U, V, W, X>(f, ts)
    }
}

impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn apply_flat_hash_set_policy<F: Copy, U: Copy, Ts0: Copy, V: Copy, W: Copy, X: Copy>(
        f: *mut F,
        ts: *mut T,
    ) -> U
    where
        F: Call_3<*const T, T, U, Ts0, X, W>,
    {
        FlatHashSetPolicy::<T>::apply_2::<F, U, Ts0, V, W, X>(f, ts)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn apply_dictionary_entry_flat_hash_set_policy(
        f: *mut RawHashSetEmplaceDecomposable<FlatHashSetPolicy<DictionaryEntry<T>>>,
        ts: *const DictionaryEntry<T>,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>, bool>
    where
        raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmall_2<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef_4: New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        FlatHashSetPolicy::<DictionaryEntry<T>>::apply_emplace_decomposable_dictionary_entry(f, ts)
    }
}

impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<i32, T>> {
    /// Returns the "value" (as opposed to the "key") portion of the element. Used
    /// by maps to implement `operator[]`, `at()` and `insert_or_assign()`.
    #[inline]
    pub unsafe fn value(elem: *mut pair<i32, T>) -> *mut T { FlatHashMapPolicyBase::value::<i32, T>(elem) }
}
