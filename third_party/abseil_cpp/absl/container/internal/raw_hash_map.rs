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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::base::hashing::hash;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_5da91, container_internal_raw_hash_set_60269,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_ASTNode_ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::imports::ThrowStdOutOfRange;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::equal_to_pair_OpIndex_i32;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_1028, pair_BasicBlock_ptr_MaybeSnapshot, pair_DeoptFrame_ptr_pair_Register_i32, pair_NodeBase_ptr_Snapshot,
    pair_const_BlockIndex_035c, pair_const_OpIndex_ZoneVector_OpIndex, pair_const_V_String__c781, pair_const_i32_9ae8,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::Instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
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
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_Register_1_GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_3338, ZoneAllocator_3628, ZoneAllocator_3672,
    ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_5449, ZoneAllocator_5e4d, ZoneAllocator_6244,
    ZoneAllocator_6e76, ZoneAllocator_7189, ZoneAllocator_93c7, ZoneAllocator_9cbb, ZoneAllocator_eebc,
    ZoneAllocator_f68d, ZoneAllocator_pair_const_AllocateOp_ptr_u32, ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis, ZoneAllocator_pair_const_ObjectField_Key,
    ZoneAllocator_pair_const_OpIndex_BlockIndex, ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ZoneAllocator_pair_const_ValueNode_ptr_isize, ZoneAllocator_pair_const_u32_u32,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector_pair_Phi_ptr_Key;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot,
    FlatHashMapPolicy_BlockIndex_6995, FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    FlatHashMapPolicy_NodeBase_ptr_Snapshot, FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
    FlatHashMapPolicy_V_String__6c52, FlatHashMapPolicy_i32_2a0c, FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_61e2b;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_pair_OpIndex_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_map_b3e01<Policy> {
    pub base: container_internal_raw_hash_set_60269<Policy>,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<T, U>> {
    #[inline]
    pub unsafe fn new_T<const N: bool, V: Copy, W: Copy>(p1: *mut Self) -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_new_T_7680f::<
                N,
                map_slot_type<T, U>,
                V,
                W,
            >(p1 as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, U>>),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn container_internal_dtor_3be67(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_dtor_70871(
            this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, U>>,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_aedf3(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_dtor_e8eed(
            this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, U>>,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_b86ef(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_dtor_66f8d(
            this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy<T, U>>,
        );
    }

    #[inline]
    pub unsafe fn container_internal_new_718d1() -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_new_24cad(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn container_internal_new_702b9() -> Self {
        Self {
            base: container_internal_raw_hash_set_60269::<FlatHashMapPolicy<T, U>>::container_internal_new_ce5b9(),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type raw_hash_map_a29d =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_a4d1 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_869e =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type raw_hash_map_62c9 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_map_064a1<Policy, Params0, Params1, Params2> {
    pub base: container_internal_raw_hash_set_61e2b<Policy, Params0, Params1, Params2>,
    pub _of: std::marker::PhantomData<(Policy, Params0, Params1, Params2)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_map_8a4b = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*const AstRawString, i32>,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    ZoneAllocator_pair_const_AstRawString_ptr_i32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_9595 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*const Instruction, SourcePosition>,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_423c = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_6e76,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_a461 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*const AllocateOp, u32>,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_6d01 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>,
    HashEq_Hash<*const BasicBlock>,
    HashEq_Eq<*const BasicBlock>,
    ZoneAllocator_4cc7,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_75d1 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_raw_hash_map_e1163<Policy, Params0> {
    pub base: container_internal_raw_hash_set_5da91<Policy, Params0>,
    pub _of: std::marker::PhantomData<(Policy, Params0)>,
}

#[cfg(feature = "v8")]
pub type raw_hash_map_d2b8 =
    container_internal_raw_hash_map_e1163<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_FlatHashMapPolicy_i32_i32 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_a222 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<i32, vector_ASTNode_ptr>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_cab4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_i32_2a0c,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    ZoneAllocator<pair_const_i32_9ae8>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_34be = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_643d =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_FlatHashMapPolicy_State_ptr_i32 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type raw_hash_map_1f97 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_e356 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
    Hash_pair_OpIndex_i32,
    equal_to_pair_OpIndex_i32,
    ZoneAllocator<pair_1028>,
>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_FlatHashMapPolicy_string_string =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<string, string>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_bef9 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_e786 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_171c = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<u32, u32>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    ZoneAllocator_pair_const_u32_u32,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_be86 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_f21a =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_FlatHashMapPolicy_usize_i32 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type raw_hash_map_5172 =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_e56d =
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_94c3 = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_10df = container_internal_raw_hash_map_e1163<
    FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
    hash_MutablePage_ptr,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_991b = container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type raw_hash_map_dcfe = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_b5e4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_BlockIndex_6995,
    Hash<BlockIndex>,
    __Cr_equal_to_7c429<BlockIndex>,
    ZoneAllocator<pair_const_BlockIndex_035c>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_53b4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
    ZoneAllocator_93c7,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_7ff4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_5dd3 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, BaseData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_6d5e = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, BlockIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_6ad4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_5e4d,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_e44a = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_9cbb,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_23c6 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_6244,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_3545 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_3338,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_f846 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_V_String__6c52,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_7950 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_7189,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_c881 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_9858 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_5449,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_cd73 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_2dff = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_eebc,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_7b28 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_29b4 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
    HashEq_Hash<*mut LoadTaggedField>,
    HashEq_Eq<*mut LoadTaggedField>,
    ZoneAllocator_2516,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_81ac = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
    ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_9532 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<ObjectField, Key>,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_408a = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_f68d,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_9039 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut Phi, *mut Phi>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_2057 = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut ValueNode, isize>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_b25f = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_40c4,
>;

#[cfg(feature = "v8")]
pub type raw_hash_map_d3fc = container_internal_raw_hash_map_064a1<
    FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_3672,
>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy> container_internal_raw_hash_map_e1163<FlatHashMapPolicy<*mut T, U>, Params0> {
    #[inline]
    pub unsafe fn container_internal_new_9d9ed() -> Self {
        Self { base: container_internal_raw_hash_set_5da91::<FlatHashMapPolicy<*mut T, U>, Params0>::container_internal_new_9b3e7(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    container_internal_raw_hash_map_064a1<
        FlatHashMapPolicy<*mut T, U>,
        HashEq_Hash<*mut T>,
        HashEq_Eq<*mut T>,
        ZoneAllocator<pair<*mut T, U>>,
    >
{
    #[inline]
    pub unsafe fn at(this: *mut Self, key: *const *mut T) -> *mut U {
        let it = container_internal_raw_hash_set_61e2b::<
            FlatHashMapPolicy<*mut T, U>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
        >::container_internal_find_T_3509_929b7(
            this as *mut container_internal_raw_hash_set_61e2b<
                FlatHashMapPolicy<*mut T, U>,
                HashEq_Hash<*mut T>,
                HashEq_Eq<*mut T>,
                ZoneAllocator<pair<*mut T, U>>,
            >,
            key,
        );
        if container_internal_raw_hash_set_61e2b::<
            FlatHashMapPolicy<*mut T, U>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
        >::unchecked_equals(
            it,
            container_internal_raw_hash_set_61e2b::<
                FlatHashMapPolicy<*mut T, U>,
                HashEq_Hash<*mut T>,
                HashEq_Eq<*mut T>,
                ZoneAllocator<pair<*mut T, U>>,
            >::end::<map_slot_type<*mut T, U>>(
                this as *mut container_internal_raw_hash_set_61e2b<
                    FlatHashMapPolicy<*mut T, U>,
                    HashEq_Hash<*mut T>,
                    HashEq_Eq<*mut T>,
                    ZoneAllocator<pair<*mut T, U>>,
                >,
            ),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut T, U>(container_internal_raw_hash_set_61e2b::<
            FlatHashMapPolicy<*mut T, U>,
            HashEq_Hash<*mut T>,
            HashEq_Eq<*mut T>,
            ZoneAllocator<pair<*mut T, U>>,
        >::unchecked_deref(it))
    }
}
