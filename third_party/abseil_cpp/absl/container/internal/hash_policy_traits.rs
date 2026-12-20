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

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector_i32, vector_u16};
use crate::lib::string::string;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, EqualElement_i32_equal_to_i32, EqualElement_u32_equal_to_u32, EqualElement_usize_equal_to_usize,
    HashElement, HashElement_Hash_i32_1_0, HashElement_Hash_u32_1_0, HashElement_Hash_usize_1_0,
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_Tagged_HeapObject_1;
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
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_Register_1_GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object_KeyEqualSafe;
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
use crate::src::zone::zone_containers::ZoneVector_pair_Phi_ptr_Key;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_f50e, flat_hash_set_string_view_8258,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_OpIndex_equal_to_OpIndex, EqualElement_mutrtcvoid_Eq, EqualElement_string_view_StringEq,
    HashElement_Hash_OpIndex_1_0, HashElement_StringHash_1_0,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};

/// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits<Policy> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Policy>,
}

#[cfg(feature = "v8")]
pub type hash_policy_traits_84c8 = hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_4b9c =
    hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_dc60 = hash_policy_traits<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>;

#[cfg(feature = "redline")]
pub type hash_policy_traits_6670 = hash_policy_traits<FlatHashMapPolicy<*const Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_38ac = hash_policy_traits<FlatHashMapPolicy<*const AstRawString, i32>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_e3f1 = hash_policy_traits<FlatHashMapPolicy<*const Instruction, SourcePosition>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_3761 = hash_policy_traits<FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_3825 = hash_policy_traits<FlatHashMapPolicy<*const AllocateOp, u32>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_b4bb = hash_policy_traits<FlatHashMapPolicy<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_32d4 = hash_policy_traits<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_28b8 = hash_policy_traits<FlatHashMapPolicy<*mut BasePage, isize>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_FlatHashMapPolicy_i32_i32 = hash_policy_traits<FlatHashMapPolicy<i32, i32>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_0f75 = hash_policy_traits<FlatHashMapPolicy<i32, vector_ASTNode_ptr>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_b779 = hash_policy_traits<FlatHashMapPolicy<i32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_815f =
    hash_policy_traits<FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_FlatHashMapPolicy_State_ptr_i32 =
    hash_policy_traits<FlatHashMapPolicy<*mut DFA_State, i32>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_FlatHashMapPolicy_Regexp_ptr_i32 = hash_policy_traits<FlatHashMapPolicy<*mut Regexp, i32>>;

#[cfg(feature = "redline")]
pub type hash_policy_traits_28f1 = hash_policy_traits<FlatHashMapPolicy<*mut Scope, flat_hash_set_string_view_8258>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_9e95 = hash_policy_traits<FlatHashMapPolicy<string, unique_ptr_MoveOnlyAny>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_57ed = hash_policy_traits<FlatHashMapPolicy<string, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_FlatHashMapPolicy_u32_u32 = hash_policy_traits<FlatHashMapPolicy<u32, u32>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_6732 = hash_policy_traits<FlatHashMapPolicy<u32, *mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_b36b = hash_policy_traits<FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_FlatHashMapPolicy_usize_i32 = hash_policy_traits<FlatHashMapPolicy<usize, i32>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_357f = hash_policy_traits<FlatHashMapPolicy<SnapshotScopeId, *mut SnapshotSourceScopeData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_5583 = hash_policy_traits<FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_27db = hash_policy_traits<FlatHashMapPolicy<*mut Isolate, vector_PooledPage>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_ac24 = hash_policy_traits<FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_2972 =
    hash_policy_traits<FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_6b5c = hash_policy_traits<FlatHashMapPolicy<WasmCodePointer, u32>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_491c =
    hash_policy_traits<FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_6817 =
    hash_policy_traits<FlatHashMapPolicy<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_4288 = hash_policy_traits<FlatHashMapPolicy<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_c186 = hash_policy_traits<FlatHashMapPolicy<OpIndex, BlockIndex>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_f1c5 = hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_bool_NoKeyData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_3f48 =
    hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_c702 = hash_policy_traits<FlatHashMapPolicy<OpIndex, SnapshotTableKey_ValueType_NoKeyData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_08b2 =
    hash_policy_traits<FlatHashMapPolicy<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_62b5 =
    hash_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_5f72 = hash_policy_traits<FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_20d9 = hash_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_9a25 = hash_policy_traits<FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_dbee = hash_policy_traits<FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_9039 = hash_policy_traits<FlatHashMapPolicy<ObjectField, Key>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_e6ff =
    hash_policy_traits<FlatHashMapPolicy<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_8f50 = hash_policy_traits<FlatHashMapPolicy<*mut Phi, *mut Phi>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_cd7b = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, isize>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_f58b = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_f2e5 = hash_policy_traits<FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_5e0d = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_0297 = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_9e87 = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type hash_policy_traits_0bb6 = hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<vector_u16>>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_FlatHashSetPolicy_Tagged_String_ =
    hash_policy_traits<FlatHashSetPolicy<internal_Tagged_c3d49<String_, Tagged_HeapObject>>>;

#[cfg(feature = "v8")]
pub type hash_policy_traits_FlatHashSetPolicy_V_None_ = hash_policy_traits<FlatHashSetPolicy<V<None_>>>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<*const T, U>> {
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
    pub unsafe fn container_internal_apply_T_T_130_6cb1b(
        f: *mut EqualElement<*const T, HashEq_Eq<*const T>, *const T>,
        ts: *mut pair<*const T, U>,
    ) -> bool {
        FlatHashMapPolicyBase::container_internal_apply_T_T_660_47221::<T, U>(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_130_a234f(
        f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
        ts: *mut pair<*const T, U>,
    ) -> usize {
        FlatHashMapPolicyBase::container_internal_apply_HashElement_Hash_1_0_ref_T_660_07171::<T, U>(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_90293(
        f: *mut EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>,
        ts: *mut pair<*const T, U>,
    ) -> bool {
        FlatHashMapPolicyBase::container_internal_apply_T_T_660_63345::<T, U>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> hash_policy_traits<FlatHashMapPolicy<*mut T, U>> {
    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_9522d<V: Copy>(
        f: *mut EqualElement<*mut V, HashEq_Eq<*mut T>, *mut V>,
        ts: *mut pair<*mut T, U>,
    ) -> bool {
        FlatHashMapPolicyBase::container_internal_apply_T_T_660_3f057::<V, T, U>(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_130_a5fc7(
        f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
        ts: *mut pair<*mut T, U>,
    ) -> usize {
        FlatHashMapPolicyBase::container_internal_apply_HashElement_Hash_1_0_ref_T_660_9a85d::<T, U>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<i32, T>> {
    #[inline]
    pub unsafe fn apply_EqualElement_i32_equal_to_i32_ref(
        f: *mut EqualElement_i32_equal_to_i32,
        ts: *mut pair<i32, T>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_i32_equal_to_i32_ref::<T>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_i32_1_0_ref(f: *mut HashElement_Hash_i32_1_0, ts: *mut pair<i32, T>) -> usize {
        FlatHashMapPolicyBase::apply_HashElement_Hash_i32_1_0_ref::<T>(f, ts)
    }

    /// Returns the "value" (as opposed to the "key") portion of the element. Used
    /// by maps to implement `operator[]`, `at()` and `insert_or_assign()`.
    #[inline]
    pub unsafe fn value(elem: *mut pair<i32, T>) -> *mut T { FlatHashMapPolicyBase::value::<i32, T>(elem) }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<string, T>> {
    #[inline]
    pub unsafe fn apply_EqualElement_string_view_StringEq_ref(
        f: EqualElement_string_view_StringEq,
        ts: *mut pair<string, T>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_string_view_StringEq_ref::<T>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_HashElement_StringHash_1_0_ref(
        f: *mut HashElement_StringHash_1_0,
        ts: *mut pair<string, T>,
    ) -> usize {
        FlatHashMapPolicyBase::apply_HashElement_StringHash_1_0_ref::<T>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<u32, T>> {
    #[inline]
    pub unsafe fn apply_EqualElement_u32_equal_to_u32_ref(
        f: *mut EqualElement_u32_equal_to_u32,
        ts: *mut pair<u32, T>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_u32_equal_to_u32_ref::<T>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_u32_1_0_ref(f: *mut HashElement_Hash_u32_1_0, ts: *mut pair<u32, T>) -> usize {
        FlatHashMapPolicyBase::apply_HashElement_Hash_u32_1_0_ref::<T>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<usize, T>> {
    #[inline]
    pub unsafe fn apply_EqualElement_usize_equal_to_usize_ref(
        f: *mut EqualElement_usize_equal_to_usize,
        ts: *mut pair<usize, T>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_usize_equal_to_usize_ref::<T>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_usize_1_0_ref(
        f: *mut HashElement_Hash_usize_1_0,
        ts: *mut pair<usize, T>,
    ) -> usize {
        FlatHashMapPolicyBase::apply_HashElement_Hash_usize_1_0_ref::<T>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn apply_EqualElement_mutrtcvoid_Eq_ref(
        f: *mut EqualElement_mutrtcvoid_Eq,
        ts: *mut pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_mutrtcvoid_Eq_ref::<T>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashMapPolicy<OpIndex, T>> {
    #[inline]
    pub unsafe fn apply_EqualElement_OpIndex_equal_to_OpIndex_ref(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        ts: *mut pair<OpIndex, T>,
    ) -> bool {
        FlatHashMapPolicyBase::apply_EqualElement_OpIndex_equal_to_OpIndex_ref::<T>(f, ts)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_OpIndex_1_0_ref(
        f: *mut HashElement_Hash_OpIndex_1_0,
        ts: *mut pair<OpIndex, T>,
    ) -> usize {
        FlatHashMapPolicyBase::apply_HashElement_Hash_OpIndex_1_0_ref::<T>(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<*const T>> {
    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_c9657(
        f: *mut EqualElement<*const T, HashEq_Eq<*const T>, *const T>,
        ts: *mut *const T,
    ) -> bool {
        FlatHashSetPolicy::<*const T>::container_internal_apply_T_T_585_f772f(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_218a7(
        f: *mut EqualElement<*mut T, HashEq_Eq<*const T>, *mut T>,
        ts: *mut *const T,
    ) -> bool {
        FlatHashSetPolicy::<*const T>::container_internal_apply_T_T_585_b734d(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_130_67ee9(
        f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
        ts: *mut *const T,
    ) -> usize {
        FlatHashSetPolicy::<*const T>::container_internal_apply_HashElement_Hash_1_0_ref_T_585_f4835(f, ts)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<*mut T>> {
    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_e3761<U: Copy>(
        f: *mut EqualElement<*mut U, HashEq_Eq<*mut T>, *mut U>,
        ts: *mut *mut T,
    ) -> bool {
        FlatHashSetPolicy::<*mut T>::container_internal_apply_T_T_585_5697b::<U>(f, ts)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_130_c985d(
        f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
        ts: *mut *mut T,
    ) -> usize {
        FlatHashSetPolicy::<*mut T>::container_internal_apply_HashElement_Hash_1_0_ref_T_585_4ea85(f, ts)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_e1f67(
        f: *mut EqualElement<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        ts: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        FlatHashSetPolicy::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::container_internal_apply_T_T_585_aeaf3(
            f, ts,
        )
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_130_d1dcf(
        f: *mut HashElement<Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>, true, 0>,
        ts: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> usize {
        FlatHashSetPolicy::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::container_internal_apply_T_T_585_ec747(
            f, ts,
        )
    }
}

#[cfg(feature = "v8")]
impl hash_policy_traits<FlatHashSetPolicy_f50e> {
    #[inline]
    pub unsafe fn apply_Tagged_ea67_ref<T: Copy>(
        f: EqualElement<
            internal_Tagged_c3d49<T, Tagged_HeapObject>,
            Object_KeyEqualSafe,
            internal_Tagged_c3d49<T, Tagged_HeapObject>,
        >,
        ts: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    ) -> bool {
        FlatHashSetPolicy_f50e::apply_Tagged_ea67_ref::<T>(f, ts)
    }
}
