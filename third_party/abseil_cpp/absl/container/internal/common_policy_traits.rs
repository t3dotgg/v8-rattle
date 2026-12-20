// Copyright 2022 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::memory;
use crate::lib::memory::{ConstructAt, allocator, allocator_traits};
use crate::lib::new::launder;
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{pair, piecewise_construct_t};
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType, vector};
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::{flat_hash_map, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{Element, FlatHashMapPolicy, Transfer};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Construct, map_slot_policy, map_slot_type,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::node_slot_policy;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_map::DeleteElement;
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocatorStringDictionaryEntry;
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorASTNodePtrAllocator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicyString;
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
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVectorPhi;

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsTraceDescriptor =
    common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsWrapperInfo = common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsHeapEntryHeapObjectHeader =
    common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type CommonPolicyTraitsNode = common_policy_traits<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsI32AstRawString = common_policy_traits<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsSourcePosition = common_policy_traits<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsAllocateOp = common_policy_traits<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsU32AllocateOp = common_policy_traits<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBasicBlockBasicBlock =
    common_policy_traits<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsNodeInfo =
    common_policy_traits<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsIsizeBasePage = common_policy_traits<FlatHashMapPolicy<*mut BasePage, isize>>;

pub type CommonPolicyTraitsI32I32 = common_policy_traits<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsASTNode = common_policy_traits<FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsHeapEntryI32 = common_policy_traits<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsGapMoveTargets = common_policy_traits<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsI32DFAState = common_policy_traits<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsI32Regexp = common_policy_traits<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type CommonPolicyTraitsStringView = common_policy_traits<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>;

pub type CommonPolicyTraitsU32U32 = common_policy_traits<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsHeapEntryU32 = common_policy_traits<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRegallocLoopInfo = common_policy_traits<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

pub type CommonPolicyTraitsI32Usize = common_policy_traits<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsSnapshotSourceScopeData =
    common_policy_traits<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsPooledVirtualMemory =
    common_policy_traits<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsPooledPage = common_policy_traits<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsTypedSlots = common_policy_traits<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>>;

pub type CommonPolicyTraitsU32WasmCodePointer = common_policy_traits<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBlockPhis = common_policy_traits<FlatHashMapPolicy<*mut Block, BlockPhis>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsOpIndex =
    common_policy_traits<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBaseData = common_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBlockIndex = common_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsStringEscapeAnalysisReducerDeduplicator =
    common_policy_traits<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsPhiPtrPairZoneVectorPtr =
    common_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBasicBlockBasicBlock_2 =
    common_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBasicBlockInlinedAllocation =
    common_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsCandidateStatus =
    common_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsValueNodeLoadTaggedField =
    common_policy_traits<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsKey = common_policy_traits<FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsPhiPtr = common_policy_traits<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsIsizeValueNode = common_policy_traits<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsBasicBlockValueNode =
    common_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsValueNodeValueNode = common_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsI32Vector = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsU8 = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsU16 = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>>;

pub type CommonPolicyTraitsI8 = common_policy_traits<FlatHashSetPolicy<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsString = common_policy_traits<FlatHashSetPolicy<Tagged<String>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsJSObject = common_policy_traits<FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsNone = common_policy_traits<FlatHashSetPolicy<V<None_>>>;

/// Use go/ranked-overloads for dispatching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank0<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank1<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonPolicyTraitsRank2<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, U>> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_2<Alloc: Copy, V: Copy, W: Copy, Args0: Copy, Args1: Copy>(
        alloc_: *mut Alloc,
        slot: *mut map_slot_type<T, U>,
        args: V,
        args_4: *mut W,
    ) where
        map_slot_policy<T, U>: Construct<Alloc, T, U, V, W, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct::<Alloc, V, W, Args0, Args1>(alloc_, slot, args, args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_allocator_piecewise_construct_t(
        alloc_: *mut allocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_4: *mut tuple<*const T>,
        args_5: *mut tuple_5,
    ) where
        U: New,
    {
        FlatHashMapPolicy::<T, U>::construct_tuple_pair_allocator(alloc_, slot, args, args_4, args_5);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_zone_allocator<Args1: Copy, Args0: Copy>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_4: *mut Args1,
    ) where
        allocator_traits<ZoneAllocator<pair<T, U>>>: memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>
            + memory::Construct<*mut ZoneAllocator<pair<T, U>>, pair<T, U>, T, *mut Args1, Args0, Args1>,
    {
        FlatHashMapPolicy::<T, U>::construct_pair_zone_allocator_ptr::<Args1, Args0>(alloc_, slot, args, args_4);
    }

    /// Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    /// allocator inside `old_slot` to `new_slot` can be transferred.
    ///
    /// OPTIONAL: defaults to:
    ///
    ///     clone(new_slot, std::move(*old_slot));
    ///     destroy(old_slot);
    ///
    /// PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    /// POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    ///                UNINITIALIZED
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_allocator_ptr(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::transfer_impl_pair_allocator_ptr(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::transfer_impl_pair_zone_allocator_ptr(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_allocator_ptr_2<const N: usize, const M: usize>(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) where
        pair<T, U>: ConstructCopy<*mut pair<T, U>, N, (), (), (), (), (), (), (), (), (), (), M>
            + ConstructCopy<*mut pair<T, U>, N, (), (), (), (), (), (), (), (), (), (), M>,
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::transfer_impl_pair_allocator_ptr_2::<N, M>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_pair_zone_allocator_ptr_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::transfer_impl_pair_zone_allocator_ptr_2::<N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_pair_allocator_ptr(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<T, U>::transfer_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_pair_zone_allocator_ptr(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool>
    where
        pair<T, U>: ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        FlatHashMapPolicy::<T, U>::transfer_pair_zone_allocator_ptr(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_pair_allocator_ptr_2<const N: usize, const M: usize>(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool>
    where
        pair<T, U>: ConstructCopy<*mut pair<T, U>, N, (), (), (), (), (), (), (), (), (), (), M>
            + ConstructCopy<*mut pair<T, U>, N, (), (), (), (), (), (), (), (), (), (), M>,
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        FlatHashMapPolicy::<T, U>::transfer_pair_allocator_ptr_2::<N, M>(alloc_, new_slot, old_slot)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_pair_zone_allocator_ptr_2<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<T, U>::transfer_pair_zone_allocator_ptr_2::<N>(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<*const T, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr_pair_allocator<Args1: Copy>(
        alloc_: *mut allocator<pair<*const T, U>>,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_4: *mut U,
    ) where
        *mut pair<*const T, U>:
            ConstructAt<*const T, *mut U, *mut *const T, Args1> + ConstructAt<*const T, *mut U, *mut *const T, Args1>,
    {
        FlatHashMapPolicy::<*const T, U>::construct_ptr_pair_allocator_ptr::<Args1>(alloc_, slot, args, args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_ptr_pair_allocator_ptr(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
    ) {
        Self::transfer_impl_ptr_pair_allocator_ptr(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<*const T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_ptr_pair_allocator_ptr(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<*const T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*const T, U>::transfer_ptr_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }
}

impl<Policy: Copy> common_policy_traits<Policy> {
    #[inline]
    pub unsafe fn construct_tuple<Alloc: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Args2: Copy>(
        alloc_: *mut Alloc,
        slot: *mut T,
        args: U,
        args_4: V,
        args_5: W,
    ) where
        X: flat_hash_map::Construct<Alloc, T, U, V, W, tuple<Y>, Args2>,
    {
        <X as flat_hash_map::Construct<Alloc, T, U, V, W, tuple<Y>, Args2>>::construct(
            alloc_, slot, args, args_4, args_5,
        );
    }

    #[inline]
    pub unsafe fn construct<Alloc: Copy, T: Copy, U: Copy, V: Copy, Args0: Copy>(
        alloc_: *mut Alloc,
        slot: *mut T,
        args: U,
    ) where
        V: flat_hash_set::Construct<Alloc, T, U, Args0>,
    {
        <V as flat_hash_set::Construct<Alloc, T, U, Args0>>::construct(alloc_, slot, args);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy<Alloc: Copy, T: Copy>(alloc_: *mut Alloc, slot: *mut T) -> integral_constant<bool>
    where
        Policy: flat_hash_map::Destroy<Alloc, T>,
    {
        <Policy as flat_hash_map::Destroy<Alloc, T>>::destroy(alloc_, slot)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn destroy_allocator<T: Copy>(alloc_: *mut allocator<T>, slot: *mut *mut T)
    where
        Policy: DeleteElement<T, allocator<T>>,
    {
        node_slot_policy::<*mut T, Policy>::destroy(alloc_, slot);
    }

    #[inline]
    pub unsafe fn transfer<Alloc: Copy, T: Copy, U: Copy, const N: bool>(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
    ) where
        U: Transfer<Alloc, T, N>,
    {
        Self::transfer_impl::<Alloc, T, U, N>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<Policy> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    /// Note: we use remove_const_t so that the two overloads have different args
    /// in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element<T: Copy, U: Copy, V: Copy>(slot: *mut T) -> *mut U
    where
        V: Element<T, U>,
    {
        <V as Element<T, U>>::element(slot)
    }

    #[inline]
    pub unsafe fn transfer_uses_memcpy<const N: bool>() -> bool { N }

    /// Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator() -> bool { true }

    #[inline]
    pub unsafe fn destroy_is_trivial() -> bool { false }

    #[inline]
    pub unsafe fn transfer_impl<Alloc: Copy, T: Copy, U: Copy, const N: bool>(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank2<Policy>,
    ) -> integral_constant<bool>
    where
        U: Transfer<Alloc, T, N>,
    {
        <U as Transfer<Alloc, T, N>>::transfer(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy, Args1: Copy> common_policy_traits<FlatHashMapPolicy<T, Args1>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_allocator<U: Copy>(
        alloc_: *mut allocator<pair<T, Args1>>,
        slot: *mut map_slot_type<T, Args1>,
        args: *const U,
        args_4: *mut Args1,
    ) where
        allocator_traits<allocator<pair<T, Args1>>>: memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>
            + memory::Construct<allocator<pair<T, Args1>>, pair<T, Args1>, U, *mut Args1, *const U, Args1>,
    {
        FlatHashMapPolicy::<T, Args1>::construct_pair_allocator_ptr::<U>(alloc_, slot, args, args_4);
    }
}

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn construct_ptr_allocator(alloc_: *mut allocator<*const T>, slot: *mut *const T, args: *mut T) {
        FlatHashSetPolicy::<*const T>::construct_ptr_allocator(alloc_, slot, args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> common_policy_traits<FlatHashSetPolicy<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn construct_dictionary_entry_allocator<U: Copy>(
        alloc_: *mut allocator<DictionaryEntry<T>>,
        slot: *mut DictionaryEntry<T>,
        args: U,
    ) where
        DictionaryEntry<T>: ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        FlatHashSetPolicy::<DictionaryEntry<T>>::construct_dictionary_entry_allocator::<U>(alloc_, slot, args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> common_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn construct_vector_dictionary_entry_allocator(
        alloc_: *mut allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<vector<T, allocator<T>>>,
        args: *mut DictionaryEntry<vector<T, allocator<T>>>,
    ) {
        FlatHashSetPolicy::<DictionaryEntry<vector<T, allocator<T>>>>::construct_vector_dictionary_entry_allocator(
            alloc_, slot, args,
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator(
        alloc_: *mut allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        new_slot: *mut DictionaryEntry<vector<T, allocator<T>>>,
        old_slot: *mut DictionaryEntry<vector<T, allocator<T>>>,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>>,
    ) {
        Self::construct_vector_dictionary_entry_allocator(
            alloc_,
            new_slot,
            Self::element::<
                DictionaryEntry<vector<T, allocator<T>>>,
                DictionaryEntry<vector<T, allocator<T>>>,
                FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>,
            >(old_slot),
        );
        Self::destroy::<allocator<DictionaryEntry<vector<T, allocator<T>>>>, DictionaryEntry<vector<T, allocator<T>>>>(
            alloc_, old_slot,
        );
    }
}

#[cfg(feature = "v8")]
impl CommonPolicyTraitsJSObject {
    #[inline]
    pub unsafe fn construct_js_object<T: Copy>(
        alloc_: *mut allocator<TaggedUnion<UnionCppHeapExternalObject>>,
        slot: *mut TaggedUnion<UnionCppHeapExternalObject>,
        args: Tagged<T>,
    ) {
        FlatHashSetPolicy::<TaggedUnion<UnionCppHeapExternalObject>>::construct_js_object::<T>(alloc_, slot, args);
    }
}

impl<T: Copy> common_policy_traits<FlatHashMapPolicy<basic_string<i8>, T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_string_pair_allocator_ptr(
        alloc_: *mut allocator<pair<basic_string<i8>, T>>,
        new_slot: *mut map_slot_type<basic_string<i8>, T>,
        old_slot: *mut map_slot_type<basic_string<i8>, T>,
    ) where
        pair<basic_string<i8>, T>:
            ConstructCopy<*mut pair<basic_string<i8>, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::transfer_impl_string_pair_allocator_ptr(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank2::<FlatHashMapPolicy<basic_string<i8>, T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn transfer_impl_string_pair_allocator_ptr(
        alloc_: *mut allocator<pair<basic_string<i8>, T>>,
        new_slot: *mut map_slot_type<basic_string<i8>, T>,
        old_slot: *mut map_slot_type<basic_string<i8>, T>,
        p4: CommonPolicyTraitsRank2<FlatHashMapPolicy<basic_string<i8>, T>>,
    ) -> integral_constant<bool>
    where
        pair<basic_string<i8>, T>:
            ConstructCopy<*mut pair<basic_string<i8>, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        FlatHashMapPolicy::<basic_string<i8>, T>::transfer_string_pair_allocator_ptr(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy> common_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn transfer_ptr<Alloc: Copy>(alloc_: *mut Alloc, new_slot: *mut T, old_slot: *mut T) {
        Self::transfer_impl_common_policy_traits_rank1::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_allocator_ptr(alloc_: *mut allocator<T>, new_slot: *mut T, old_slot: *mut T)
    where
        Self: TransferImpl<T, allocator<T>>,
    {
        <Self as TransferImpl<T, allocator<T>>>::transfer_impl(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank0::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_ptr_2<Alloc: Copy>(alloc_: *mut Alloc, new_slot: *mut T, old_slot: *mut T) {
        Self::transfer_impl_common_policy_traits_rank1_2::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            CommonPolicyTraitsRank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// This overload returns true_type for the trait below.
    /// The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> integral_constant<bool> {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder::<*mut T>(Self::element::<T, T, FlatHashSetPolicy<T>>(new_slot)).write_unaligned(*Self::element::<
            T,
            T,
            FlatHashSetPolicy<T>,
        >(old_slot));
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn transfer_impl_common_policy_traits_rank1_2<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank1<FlatHashSetPolicy<T>>,
    ) -> integral_constant<bool> {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder::<*mut T>(Self::element::<T, T, FlatHashSetPolicy<T>>(new_slot)) as *mut rt::c_void,
            Self::element::<T, T, FlatHashSetPolicy<T>>(old_slot) as *const rt::c_void,
            size_of::<T>(),
        );
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank0I32 = CommonPolicyTraitsRank0<FlatHashSetPolicy<DictionaryEntry<VectorI32Allocator>>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank0U8 = CommonPolicyTraitsRank0<FlatHashSetPolicy<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank0U16 = CommonPolicyTraitsRank0<FlatHashSetPolicy<DictionaryEntry<VectorU16Allocator>>>;

pub type CommonPolicyTraitsRank0String = CommonPolicyTraitsRank0<FlatHashSetPolicy<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank1String = CommonPolicyTraitsRank1<FlatHashSetPolicy<Tagged<String>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank1JSObject =
    CommonPolicyTraitsRank1<FlatHashSetPolicy<TaggedUnion<UnionCppHeapExternalObject>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank1None = CommonPolicyTraitsRank1<FlatHashSetPolicy<V<None_>>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2TraceDescriptor =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2WrapperInfo =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2HeapEntryHeapObjectHeader =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type CommonPolicyTraitsRank2Node = CommonPolicyTraitsRank2<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2I32AstRawString = CommonPolicyTraitsRank2<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2SourcePosition =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2AllocateOp =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2U32AllocateOp = CommonPolicyTraitsRank2<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BasicBlockBasicBlock =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2NodeInfo =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2IsizeBasePage = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut BasePage, isize>>;

pub type CommonPolicyTraitsRank2I32I32 = CommonPolicyTraitsRank2<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank2ASTNode = CommonPolicyTraitsRank2<FlatHashMapPolicy<i32, VectorASTNodePtrAllocator>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2HeapEntryI32 = CommonPolicyTraitsRank2<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2GapMoveTargets =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank2I32DFAState = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut DFAState, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank2I32Regexp = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type CommonPolicyTraitsRank2StringView =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>>;

pub type CommonPolicyTraitsRank2U32U32 = CommonPolicyTraitsRank2<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2HeapEntryU32 = CommonPolicyTraitsRank2<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2RegallocLoopInfo = CommonPolicyTraitsRank2<FlatHashMapPolicy<u32, RegallocLoopInfo>>;

pub type CommonPolicyTraitsRank2I32Usize = CommonPolicyTraitsRank2<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type CommonPolicyTraitsRank2SnapshotSourceScopeData =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2PooledVirtualMemory =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Isolate, VectorPooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2PooledPage = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Isolate, VectorPooledPage>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2TypedSlots =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>>;

pub type CommonPolicyTraitsRank2U32WasmCodePointer = CommonPolicyTraitsRank2<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BlockPhis = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Block, BlockPhis>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2OpIndex =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BaseData = CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BlockIndex = CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2StringEscapeAnalysisReducerDeduplicator =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2PhiPtrPairZoneVectorPtr =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BasicBlockBasicBlock_2 =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BasicBlockInlinedAllocation =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2CandidateStatus =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2ValueNodeLoadTaggedField =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2Key =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2PhiPtr = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2IsizeValueNode = CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2BasicBlockValueNode =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type CommonPolicyTraitsRank2ValueNodeValueNode =
    CommonPolicyTraitsRank2<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

pub trait TransferImpl<T, Alloc>: Sized {
    unsafe fn transfer_impl(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<T>>,
    );
}

#[cfg(feature = "unittests")]
impl TransferImpl<DictionaryEntry<basic_string<i8>>, AllocatorStringDictionaryEntry>
    for common_policy_traits<FlatHashSetPolicyString>
{
    #[inline(always)]
    unsafe fn transfer_impl(
        alloc_: *mut AllocatorStringDictionaryEntry,
        new_slot: *mut DictionaryEntry<basic_string<i8>>,
        old_slot: *mut DictionaryEntry<basic_string<i8>>,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicyString>,
    ) {
        common_policy_traits::<FlatHashSetPolicyString>::transfer_impl_allocator_string_dictionary_entry_allocator(
            alloc_, new_slot, old_slot, p4,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    TransferImpl<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>
    for common_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>>
{
    #[inline(always)]
    unsafe fn transfer_impl(
        alloc_: *mut allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        new_slot: *mut DictionaryEntry<vector<T, allocator<T>>>,
        old_slot: *mut DictionaryEntry<vector<T, allocator<T>>>,
        p4: CommonPolicyTraitsRank0<FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>>,
    ) {
        common_policy_traits::<FlatHashSetPolicy<DictionaryEntry<vector<T, allocator<T>>>>>::transfer_impl_allocator(
            alloc_, new_slot, old_slot, p4,
        )
    }
}

#[cfg(feature = "unittests")]
impl TransferImpl<basic_string<i8>, allocator<basic_string<i8>>> for CommonPolicyTraitsI8 {
    #[inline(always)]
    unsafe fn transfer_impl(
        alloc_: *mut allocator<basic_string<i8>>,
        new_slot: *mut basic_string<i8>,
        old_slot: *mut basic_string<i8>,
        p4: CommonPolicyTraitsRank0String,
    ) {
        CommonPolicyTraitsI8::transfer_impl_allocator_string_allocator(alloc_, new_slot, old_slot, p4)
    }
}
