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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__new::launder::launder;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{map_slot_policy, map_slot_type};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::node_slot_policy;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_ASTNode_ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_9bdd;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{SmallVector_Tagged_HeapObject_1, SmallVector_u8_8};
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
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, SnapshotTableKey_MapMaskAndOr_NoKeyData, SnapshotTableKey_ValueNode_ptr_NoKeyData,
    SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector_pair_Phi_ptr_Key;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_f50e, flat_hash_set_string_view_8258,
};

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type common_policy_traits_a935 = common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_d023 =
    common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_34a5 = common_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type common_policy_traits_517e = common_policy_traits<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3251 = common_policy_traits<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9f56 = common_policy_traits<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_c855 = common_policy_traits<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_488b = common_policy_traits<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_709a = common_policy_traits<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_7196 =
    common_policy_traits<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9ab1 = common_policy_traits<FlatHashMapPolicy<*mut BasePage, isize>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_i32_i32 = common_policy_traits<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_602a = common_policy_traits<FlatHashMapPolicy<i32, vector_ASTNode_ptr>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_8dfa = common_policy_traits<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_afba =
    common_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_State_ptr_i32 =
    common_policy_traits<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 =
    common_policy_traits<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type common_policy_traits_53d9 =
    common_policy_traits<FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_string_string = common_policy_traits<FlatHashMapPolicy<string, string>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_45f0 = common_policy_traits<FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_03ea = common_policy_traits<FlatHashMapPolicy<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashMapPolicy_u32_u32 = common_policy_traits<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fcfe = common_policy_traits<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_1ae7 = common_policy_traits<FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_usize_i32 = common_policy_traits<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_2cc3 =
    common_policy_traits<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5079 = common_policy_traits<FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9ac8 = common_policy_traits<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_322b = common_policy_traits<FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_cfd5 =
    common_policy_traits<FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fffa = common_policy_traits<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5b46 =
    common_policy_traits<FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_d2a3 =
    common_policy_traits<FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_85b7 = common_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fbd0 = common_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_36c2 = common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3ffd =
    common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_482f =
    common_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_6ec9 =
    common_policy_traits<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_8aae =
    common_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_ab43 = common_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_b4a0 = common_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9679 = common_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_641a = common_policy_traits<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_56b5 = common_policy_traits<FlatHashMapPolicy<ObjectField, Key>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_313e =
    common_policy_traits<FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_e84d = common_policy_traits<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_4c55 = common_policy_traits<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5e14 = common_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3486 = common_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_d02b = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_9972 = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_9307 = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_da82 = common_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_u16>>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashSetPolicy_Tagged_String_ =
    common_policy_traits<FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashSetPolicy_V_None_ = common_policy_traits<FlatHashSetPolicy<V<None_>>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_e33d = common_policy_traits<map_slot_policy<u32, SmallVector_u8_8>>;

#[cfg(feature = "v8")]
impl<T: Copy, Args1: Copy> common_policy_traits<FlatHashMapPolicy<T, Args1>> {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_52_139b9(
        alloc_: *mut allocator<pair<T, Args1>>,
        slot: *mut map_slot_type<T, Args1>,
        args: *const T,
        args_4: *mut Args1,
    ) {
        FlatHashMapPolicy::<T, Args1>::container_internal_construct_T_T_T_T_691_e3ea7(alloc_, slot, args, args_4);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_52_c250f(
        alloc_: *mut allocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_4: *mut U,
    ) {
        FlatHashMapPolicy::<T, U>::container_internal_construct_T_T_T_T_691_130b7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_52_6323d(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        slot: *mut map_slot_type<T, U>,
        args: *mut T,
        args_4: *mut U,
    ) {
        FlatHashMapPolicy::<T, U>::container_internal_construct_T_T_T_T_691_421d3(alloc_, slot, args, args_4);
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
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_fdca7(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_0222d(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_f04e5<V: Copy, const N: bool>(
        alloc_: *mut ZoneAllocator<V>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_b1a6b::<V, N>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_fd835<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_a74fd::<N>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    /// Note: we use remove_const_t so that the two overloads have different args
    /// in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn container_internal_element_T_85_aed8b(slot: *mut map_slot_type<T, U>) -> *mut pair<T, U> {
        FlatHashMapPolicy::<T, U>::element(slot)
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_0222d(
        alloc_: *mut allocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<T, U>::container_internal_transfer_T_T_T_702_db2dd(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_b1a6b<V: Copy, const N: bool>(
        alloc_: *mut ZoneAllocator<V>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<T, U>::container_internal_transfer_T_T_T_702_b0f6b::<V, N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_a74fd<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<T, U>>,
        new_slot: *mut map_slot_type<T, U>,
        old_slot: *mut map_slot_type<T, U>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<T, U>::container_internal_transfer_T_T_T_702_f46ef::<N>(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<*const T, U>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_52_34e85(
        alloc_: *mut allocator<pair<*const T, U>>,
        slot: *mut map_slot_type<*const T, U>,
        args: *mut *const T,
        args_4: *mut U,
    ) {
        FlatHashMapPolicy::<*const T, U>::container_internal_construct_T_T_T_T_691_9998f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_72f81(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_1fe6d(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<*const T, U>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_1fe6d(
        alloc_: *mut allocator<pair<*const T, U>>,
        new_slot: *mut map_slot_type<*const T, U>,
        old_slot: *mut map_slot_type<*const T, U>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<*const T, U>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*const T, U>::container_internal_transfer_T_T_T_702_4fc83(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, __Cr_vector_a38e9<U, allocator<U>>>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_4255f(
        alloc_: *mut allocator<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>,
        slot: *mut map_slot_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const T>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<T, __Cr_vector_a38e9<U, allocator<U>>>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_145a5(alloc_, slot, args, args_4, args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> common_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>> {
    #[inline]
    pub unsafe fn construct_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const i32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::construct_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, slot, args, args_4, args_5);
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::destroy(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        Self::transfer_impl_allocator_pair_const_i32_GapMoveTargets_ptr(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::transfer_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> common_policy_traits<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn construct_Isolate_ptr_ref(
        alloc_: *mut allocator<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const *mut Isolate,
        args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        FlatHashMapPolicy::<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>::construct_Isolate_ptr_ref(
            alloc_, slot, args, args_4,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<T, *mut U>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_f109f(
        alloc_: *mut ZoneAllocator<pair<T, *mut U>>,
        slot: *mut map_slot_type<T, *mut U>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const T>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<T, *mut U>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_c8cfd(alloc_, slot, args, args_4, args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> common_policy_traits<FlatHashMapPolicy<*mut T, *mut U>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_52_5d8e5(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut T>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*mut T, *mut U>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_05745(alloc_, slot, args, args_4, args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> common_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_52_a276b(alloc_: *mut allocator<T>, slot: *mut T, args: T) {
        FlatHashSetPolicy::<T>::container_internal_construct_T_T_T_568_5af8d(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_52_093e5(alloc_: *mut ZoneAllocator<T>, slot: *mut T, args: T) {
        FlatHashSetPolicy::<T>::container_internal_construct_T_T_T_568_f86ab(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_8141f<Alloc: Copy>(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank1_129_52e4b::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_2a9c9<Alloc: Copy>(
        alloc_: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank1_129_c47eb::<Alloc>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank1::<FlatHashSetPolicy<T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_element_T_85_c9d7d(slot: *mut T) -> *mut T {
        FlatHashSetPolicy::<T>::element(slot)
    }

    /// This overload returns true_type for the trait below.
    /// The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank1_129_52e4b<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: common_policy_traits_Rank1<FlatHashSetPolicy<T>>,
    ) -> integral_constant<bool> {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder::<*mut T>(Self::container_internal_element_T_85_c9d7d(new_slot))
            .write_unaligned(*Self::container_internal_element_T_85_c9d7d(old_slot));
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank1_129_c47eb<Alloc: Copy>(
        p1: *mut Alloc,
        new_slot: *mut T,
        old_slot: *mut T,
        p4: common_policy_traits_Rank1<FlatHashSetPolicy<T>>,
    ) -> integral_constant<bool> {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder::<*mut T>(Self::container_internal_element_T_85_c9d7d(new_slot)) as *mut rt::c_void,
            Self::container_internal_element_T_85_c9d7d(old_slot) as *const rt::c_void,
            size_of::<T>(),
        );
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> common_policy_traits<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_52_5e711(
        alloc_: *mut allocator<*const T>,
        slot: *mut *const T,
        args: *mut T,
    ) {
        FlatHashSetPolicy::<*const T>::container_internal_construct_T_T_T_568_cb1b5(alloc_, slot, args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> common_policy_traits<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_52_6cad7(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        FlatHashSetPolicy::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::container_internal_construct_T_T_T_568_c1675(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_52_5dac5(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        FlatHashSetPolicy::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::container_internal_construct_T_T_T_568_c6d2d(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn destroy(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> integral_constant<bool> {
        FlatHashSetPolicy::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::destroy(alloc_, slot)
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_ea635(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        new_slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        old_slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        Self::transfer_impl(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank0::<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl(
        alloc_: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        new_slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        old_slot: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        p4: common_policy_traits_Rank0<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>,
    ) {
        Self::container_internal_construct_T_T_T_52_5dac5(
            alloc_,
            new_slot,
            Self::container_internal_element_T_85_c9d7d(old_slot),
        );
        Self::destroy(alloc_, old_slot);
    }
}

#[cfg(feature = "v8")]
impl common_policy_traits<FlatHashSetPolicy_f50e> {
    #[inline]
    pub unsafe fn construct_allocator_9bdd_ptr<T: Copy>(
        alloc_: *mut allocator_9bdd,
        slot: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        args: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        FlatHashSetPolicy_f50e::construct_allocator_9bdd_ptr::<T>(alloc_, slot, args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> common_policy_traits<FlatHashMapPolicy<string, T>> {
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_f43a1(
        alloc_: *mut allocator<pair<string, T>>,
        new_slot: *mut map_slot_type<string, T>,
        old_slot: *mut map_slot_type<string, T>,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_5214f(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy<string, T>> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_5214f(
        alloc_: *mut allocator<pair<string, T>>,
        new_slot: *mut map_slot_type<string, T>,
        old_slot: *mut map_slot_type<string, T>,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy<string, T>>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<string, T>::container_internal_transfer_T_T_T_702_b7ab5(alloc_, new_slot, old_slot)
    }
}

#[cfg(feature = "v8")]
impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_e1d7_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) {
        Self::transfer_impl_map_slot_type_Isolate_ptr_e1d7_ptr::<T>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_5079_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_map_slot_type_Isolate_ptr_e1d7_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        p4: common_policy_traits_5079_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Isolate, vector_PooledVirtualMemory>::transfer_map_slot_type_Isolate_ptr_e1d7_ptr::<T>(
            alloc_, new_slot, old_slot,
        )
    }
}

#[cfg(feature = "v8")]
impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_vector_PooledPage_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) {
        Self::transfer_impl_map_slot_type_Isolate_ptr_vector_PooledPage_ptr::<T>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_9ac8_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_map_slot_type_Isolate_ptr_vector_PooledPage_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
        p4: common_policy_traits_9ac8_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Isolate, vector_PooledPage>::transfer_map_slot_type_Isolate_ptr_vector_PooledPage_ptr::<
            T,
        >(alloc_, new_slot, old_slot)
    }
}

impl<Policy: Copy> common_policy_traits<Policy> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_76_208ed<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut *mut T,
        old_slot: *mut *mut T,
    ) {
        Self::container_internal_transfer_impl_T_T_T_Rank2_117_2d3ad::<T>(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<Policy> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn container_internal_element_T_85_63bd5<T: Copy>(slot: *mut *mut T) -> *mut T {
        node_slot_policy::<*mut T, Policy>::element(slot)
    }

    #[inline]
    pub unsafe fn transfer_uses_memcpy<const N: bool>() -> bool { N }

    /// Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial<const N: bool>() -> bool { N }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn container_internal_transfer_impl_T_T_T_Rank2_117_2d3ad<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut *mut T,
        old_slot: *mut *mut T,
        p4: common_policy_traits_Rank2<Policy>,
    ) -> integral_constant<bool> {
        node_slot_policy::<*mut T, Policy>::transfer(alloc_, new_slot, old_slot)
    }
}

/// Use go/ranked-overloads for dispatching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_Rank0<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "unittests")]
pub type common_policy_traits_d02b_Rank0 = common_policy_traits_Rank0<FlatHashSetPolicy<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_9972_Rank0 = common_policy_traits_Rank0<FlatHashSetPolicy<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_9307_Rank0 =
    common_policy_traits_Rank0<FlatHashSetPolicy<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_da82_Rank0 = common_policy_traits_Rank0<FlatHashSetPolicy<DictionaryEntry<vector_u16>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_Rank1<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank1 =
    common_policy_traits_Rank1<FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashSetPolicy_V_None__Rank1 = common_policy_traits_Rank1<FlatHashSetPolicy<V<None_>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_Rank2<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type common_policy_traits_a935_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_d023_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_34a5_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type common_policy_traits_517e_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3251_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9f56_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_c855_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_488b_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_709a_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_7196_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9ab1_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*mut BasePage, isize>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_i32_i32_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_602a_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<i32, vector_ASTNode_ptr>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_8dfa_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_afba_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_State_ptr_i32_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type common_policy_traits_53d9_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_45f0_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_03ea_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_FlatHashMapPolicy_u32_u32_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fcfe_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_1ae7_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_FlatHashMapPolicy_usize_i32_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type common_policy_traits_2cc3_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5079_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9ac8_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_322b_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_cfd5_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fffa_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5b46_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_d2a3_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_85b7_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_fbd0_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_36c2_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3ffd_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_482f_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_6ec9_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_8aae_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_ab43_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_b4a0_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_9679_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_641a_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_56b5_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<ObjectField, Key>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_313e_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_e84d_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_4c55_Rank2 = common_policy_traits_Rank2<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_5e14_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_3486_Rank2 =
    common_policy_traits_Rank2<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type common_policy_traits_e33d_Rank2 = common_policy_traits_Rank2<map_slot_policy<u32, SmallVector_u8_8>>;
