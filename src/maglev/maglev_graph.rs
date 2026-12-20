// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph.cc, src/maglev/maglev-graph.h

use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::unique_ptr::unique_ptr_MaglevGraphLabeller;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{
    __tree_iterator_4424, __tree_iterator_4a4b, __tree_iterator_547e, __tree_iterator_58a7, __tree_iterator_5d2e,
    __tree_iterator_7fcd, __tree_iterator_8364, __tree_iterator_a3f4, __tree_iterator_a60a, __tree_iterator_aebf,
    __tree_iterator_d05c, __tree_node_117c, __tree_node_24fd, __tree_node_2807, __tree_node_36ca, __tree_node_44d3,
    __tree_node_47e4, __tree_node_4ae9, __tree_node_5666, __tree_node_6270, __tree_node_8be6, __tree_node_bafa,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_76855, __Cr_make_pair_T_T_525_9be21, pair,
    pair_DeoptFrame_ptr_pair_Register_i32,
};
use crate::lib::__vector::vector::__Cr_vector_BasicBlock_ptr_65289;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __map_iterator, map_HeapObjectRef_8da3, map_HeapObjectRef_9a85, map_RootIndex_a9c6,
    map_i32_5a35, map_i32_62c8, map_i32_ae10, map_isize_9533, map_u32_07c7, map_usize_1d63, map_usize_29e5,
    map_usize_4ac8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::common::globals::kMaxUInt32;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    HeapNumberRef, HeapObjectRef, ObjectRef, OptionalRef, ScopeInfoRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_HeapNumber};
use crate::src::copies::base::logging::CmpEQImpl_5d94;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_builder::MaglevCallerDetails;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    DeadValue, DeoptFrame, EagerDeoptInfo, Float64Constant, HeapConstant, HoleyFloat64Constant, InitialValue,
    InlinedAllocation, Int32Constant, IntPtrConstant, LazyDeoptInfo, Node, NodeBase, RootConstant, SmiConstant,
    TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects_KNAPool;
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewNode, Tracer};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    MaglevCallSiteCandidates, SmallZoneVector_InlinedAllocation_ptr_2, ZoneAbslFlatHashMap_DeoptFrame_ptr_9842,
    ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq, ZoneMap_RootIndex_RootConstant_ptr, ZoneVector, internal_ZoneMap_b5bd3,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_DeoptFrame_ptr_pair_Register_i32;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_929b3, container_internal_op_ne_iterator_ref_iterator_ref_258f9,
    raw_hash_set_4141, raw_hash_set_4141_iterator, raw_hash_set_687d, raw_hash_set_687d_iterator,
};

impl Graph {
    pub unsafe fn UnwrapDeoptFrames(this: *mut Self) {
        let mut begin_1 =
            raw_hash_set_4141::begin::<*mut DeoptFrame>(&raw mut (*this).eager_deopt_top_frames_.base.base);
        let end_1 = raw_hash_set_4141::end::<*mut DeoptFrame>(&raw mut (*this).eager_deopt_top_frames_.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashSetPolicy<*mut DeoptFrame>,
            HashEq_Hash<*mut DeoptFrame>,
            HashEq_Eq<*mut DeoptFrame>,
            *mut DeoptFrame,
            *mut DeoptFrame,
        >(&raw const begin_1, &raw const end_1)
        {
            let top_frame = *raw_hash_set_4141_iterator::container_internal_op_deref_const_38c7b(&raw const begin_1);
            {
                rt::local!(t_1, EagerDeoptInfo);
                EagerDeoptInfo::ctor(t_1, Self::zone(this), top_frame, FeedbackSource::new());
                EagerDeoptInfo::Unwrap(t_1);
            }
            raw_hash_set_4141_iterator::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = raw_hash_set_687d::begin::<map_slot_type_DeoptFrame_ptr_pair_Register_i32>(
            &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
        );
        let end_2 = raw_hash_set_687d::end::<map_slot_type_DeoptFrame_ptr_pair_Register_i32>(
            &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
        );
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
            HashEq_Hash<*mut DeoptFrame>,
            HashEq_Eq<*mut DeoptFrame>,
            pair_DeoptFrame_ptr_pair_Register_i32,
            map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        >(&raw const begin_2, &raw const end_2)
        {
            let mut parts = *raw_hash_set_687d_iterator::container_internal_op_deref_const_30d7d(&raw const begin_2);
            let top_frame = __Cr_get_T_610_76855::<*mut DeoptFrame, pair<Register, i32>>(&raw mut parts);
            let result_location = __Cr_get_T_610_04e97::<*mut DeoptFrame, pair<Register, i32>>(&raw mut parts);
            {
                rt::local!(t_2, LazyDeoptInfo);
                LazyDeoptInfo::ctor(
                    t_2,
                    Self::zone(this),
                    *top_frame,
                    (*result_location).first,
                    (*result_location).second,
                    FeedbackSource::new(),
                );
                LazyDeoptInfo::Unwrap(t_2);
            }
            raw_hash_set_687d_iterator::op_inc(&raw mut begin_2);
        }
    }

    pub unsafe fn GetHeapNumberConstant(this: *mut Self, constant: f64) -> *mut HeapConstant {
        let mut bits = Float64::new_f64(constant).get_bits();
        let it = map_usize_1d63::find_usize_ref(&raw mut (*this).heap_number_constants_.base, &raw const bits);
        if __Cr_op_eq_T_T_414b9::<usize, *mut HeapConstant, __tree_node_117c>(
            it,
            map_usize_1d63::end(&raw mut (*this).heap_number_constants_.base),
        ) {
            let number = FactoryBase::<LocalFactory>::NewHeapNumberFromBits_1(
                LocalIsolate::factory(JSHeapBroker::local_isolate(Self::broker(this)))
                    as *mut FactoryBase<LocalFactory>,
                bits,
            );
            let mut number_ref = MakeRef_HeapNumber(
                Self::broker(this),
                JSHeapBroker::CanonicalPersistentHandle_325::<HeapNumber>(Self::broker(this), number),
            );
            let mut node = Self::CreateNewConstantNode_HeapConstant_i32_ab86(this, 0, &raw mut number_ref);
            map_usize_1d63::emplace_usize_ref(
                &raw mut (*this).heap_number_constants_.base,
                &raw mut bits,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_a3f4>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    pub unsafe fn IterateGraphAndSweepDeadBlocks_Lambda(
        this: *mut Self,
        is_dead: *mut Graph_RemoveUnreachableBlocks_Lambda_119,
    ) {
        let mut current = ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).blocks_);
        let mut last_non_dead = current;
        while current != ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).blocks_) {
            if Graph_RemoveUnreachableBlocks_Lambda_119::call(is_dead, *current) {
                BasicBlock::mark_dead(*current);
            } else {
                if current != last_non_dead {
                    // Move current to last non dead position.
                    *last_non_dead = *current;
                }
                last_non_dead = last_non_dead.add(1);
            }
            current = current.add(1);
        }
        if current != last_non_dead {
            ZoneVector::<*mut BasicBlock>::internal_resize_usize_c82b9(
                &raw mut (*this).blocks_,
                ZoneVector::<*mut BasicBlock>::size(&raw const (*this).blocks_).wrapping_sub(rt::ptr_diff(
                    current,
                    last_non_dead,
                )
                    as usize),
            );
        }
    }

    /// Resolve the scope info of a context value.
    /// An empty result means we don't statically know the context's scope.
    pub unsafe fn ContextMayAlias(
        this: *mut Self,
        context: *mut ValueNode,
        scope_info: OptionalRef<ScopeInfoRef>,
    ) -> bool {
        // TODO(verwaest): Do something better.
        true
    }

    pub unsafe fn RemoveUnreachableBlocks(this: *mut Self) {
        rt::local!(reachable_blocks, vector_bool);
        vector_bool::ctor_bool_ref(reachable_blocks, Self::max_block_id(this) as usize, &false);
        let _reachable_blocks = rt::guard(reachable_blocks);
        let mut worklist = __Cr_vector_BasicBlock_ptr_65289::new();
        let _worklist = rt::guard(&raw mut worklist);
        let initial_bb = *ZoneVector::<*mut BasicBlock>::front(Self::blocks(this));
        __Cr_vector_BasicBlock_ptr_65289::__Cr_push_back_T_7444b(&raw mut worklist, initial_bb);
        __bit_reference::<vector_bool>::op_assign(
            &mut vector_bool::op_index(reachable_blocks, BasicBlock::id(initial_bb) as usize),
            true,
        );
        while !__Cr_vector_BasicBlock_ptr_65289::empty(&raw const worklist) {
            let current = *__Cr_vector_BasicBlock_ptr_65289::back(&raw mut worklist);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_pop_back_a6347(&raw mut worklist);
            if BasicBlock::is_dead(current) {
                continue;
            }
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_7207a(
                current,
                &mut Graph_RemoveUnreachableBlocks_Lambda_101 { reachable_blocks, worklist: &raw mut worklist },
            );
            BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_ad017(
                current,
                &mut Graph_RemoveUnreachableBlocks_Lambda_110 { reachable_blocks, worklist: &raw mut worklist },
            );
        }
        // Sweep dead blocks and remove unreachable predecessors.
        Self::IterateGraphAndSweepDeadBlocks_Lambda(
            this,
            &mut Graph_RemoveUnreachableBlocks_Lambda_119 { reachable_blocks },
        );
        Self::set_may_have_unreachable_blocks(this, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_RemoveUnreachableBlocks_Lambda_101 {
    pub reachable_blocks: *mut vector_bool,
    pub worklist: *mut __Cr_vector_BasicBlock_ptr_65289,
}

impl Graph_RemoveUnreachableBlocks_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut NodeBase) {
        let catch_block = NodeBase::GetLiveCatchBlock(node);
        if catch_block.is_null() {
            return;
        }
        if BasicBlock::is_dead(catch_block) {
            return;
        }
        if !vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(catch_block) as usize).to_bool() {
            __bit_reference::<vector_bool>::op_assign(
                &mut vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(catch_block) as usize),
                true,
            );
            __Cr_vector_BasicBlock_ptr_65289::__Cr_push_back_T_7444b((*this).worklist, catch_block);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_RemoveUnreachableBlocks_Lambda_110 {
    pub reachable_blocks: *mut vector_bool,
    pub worklist: *mut __Cr_vector_BasicBlock_ptr_65289,
}

impl Graph_RemoveUnreachableBlocks_Lambda_110 {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        if !vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(succ) as usize).to_bool() {
            __bit_reference::<vector_bool>::op_assign(
                &mut vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(succ) as usize),
                true,
            );
            __Cr_vector_BasicBlock_ptr_65289::__Cr_push_back_T_7444b((*this).worklist, succ);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_RemoveUnreachableBlocks_Lambda_119 {
    pub reachable_blocks: *mut vector_bool,
}

impl Graph_RemoveUnreachableBlocks_Lambda_119 {
    #[inline]
    pub unsafe fn call(this: *const Self, bb: *mut BasicBlock) -> bool {
        if !vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(bb) as usize).to_bool() {
            return true;
        }
        // If block doesn't have a merge state, it has only one predecessor, so
        // it must be the reachable one.
        if !BasicBlock::has_state(bb) {
            return false;
        }
        if BasicBlock::is_loop(bb)
            && !vector_bool::op_index(
                (*this).reachable_blocks,
                BasicBlock::id(BasicBlock::backedge_predecessor(bb)) as usize,
            )
            .to_bool()
        {
            // If the backedge predecessor is not reachable, we can turn the loop
            // into a regular block.
            MergePointInterpreterFrameState::TurnLoopIntoRegularBlock(BasicBlock::state(bb));
        }
        let mut i = BasicBlock::predecessor_count(bb).wrapping_sub(1);
        while i >= 0 {
            if !vector_bool::op_index(
                (*this).reachable_blocks,
                BasicBlock::id(BasicBlock::predecessor_at(bb, i)) as usize,
            )
            .to_bool()
            {
                MergePointInterpreterFrameState::RemovePredecessorAt(BasicBlock::state(bb), i);
            }
            i = i.wrapping_sub(1);
        }
        false
    }
}

impl Graph {
    pub unsafe fn GetConstant(this: *mut Self, ref_: ObjectRef) -> *mut ValueNode {
        if ObjectRef::IsSmi(&raw const ref_) {
            return &raw mut (*Self::GetSmiConstant(this, ObjectRef::AsSmi(&raw const ref_))).base.base.base.base;
        }
        let mut constant = ObjectRef::AsHeapObject(&raw const ref_);
        let mut root_index = JSHeapBroker::FindRootIndex(Self::broker(this), constant);
        if root_index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Self::GetRootConstant(this, *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut root_index))
                as *mut ValueNode;
        }
        if ObjectRef::IsString(&raw const constant.base) {
            constant = StringRef::UnpackIfThin(&mut ObjectRef::AsString(&raw const constant.base), Self::broker(this))
                .base
                .base;
            root_index = JSHeapBroker::FindRootIndex(Self::broker(this), constant);
            if root_index.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return Self::GetRootConstant(
                    this,
                    *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut root_index),
                ) as *mut ValueNode;
            }
        }
        Self::GetOrAddNewConstantNode_HeapConstant_HeapObjectRef(
            this,
            &raw mut (*this).heap_constants_,
            ObjectRef::AsHeapObject(&raw const ref_),
        ) as *mut ValueNode
    }

    pub unsafe fn GetTrustedConstant(
        this: *mut Self,
        mut ref_: HeapObjectRef,
        mut tag: TrustedPointerTag,
    ) -> *mut ValueNode {
        let it =
            map_HeapObjectRef_9a85::find_HeapObjectRef_ref(&raw mut (*this).trusted_constants_.base, &raw const ref_);
        if __Cr_op_eq_T_T_414b9::<HeapObjectRef, *mut TrustedConstant, __tree_node_2807>(
            it,
            map_HeapObjectRef_9a85::end(&raw mut (*this).trusted_constants_.base),
        ) {
            let mut node = Self::CreateNewConstantNode_TrustedConstant_4d83(this, 0, &raw mut ref_, &raw mut tag);
            map_HeapObjectRef_9a85::emplace_HeapObjectRef_ref(
                &raw mut (*this).trusted_constants_.base,
                &raw mut ref_,
                &raw mut node,
            );
            return &raw mut (*node).base.base.base.base;
        }
        let _cmp = CmpEQImpl_5d94(
            TrustedConstant::tag(
                (*__map_iterator::<__tree_iterator_58a7>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            ),
            tag,
        );
        rt::check!(_cmp, V8_Fatal, c"it->second->tag() == tag");
        &raw mut (*(*__map_iterator::<__tree_iterator_58a7>::__Cr_op_arrow_const_f7497(&raw const it)).second)
            .base
            .base
            .base
            .base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCallSiteInfoCompare {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelInfo {
    pub unit: *const MaglevCompilationUnit,
    pub loop_header_offset: i32,
    pub bytecode_size: i32,
    pub header: *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTreeDebugInfo {
    pub shared: SharedFunctionInfoRef,
    pub details: *mut MaglevCallerDetails,
    pub budget: i32,
    pub order: i32,
    pub children: ZoneVector<*mut InliningTreeDebugInfo>,
}

impl InliningTreeDebugInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, shared: SharedFunctionInfoRef, details: *mut MaglevCallerDetails) -> Self {
        Self { shared, details, budget: 0, order: 0, children: ZoneVector::<*mut Self>::new(zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub compilation_info_: *mut MaglevCompilationInfo,
    pub tagged_stack_slots_: u32,
    pub untagged_stack_slots_: u32,
    pub max_call_stack_args_: u32,
    pub max_deopted_stack_size_: u32,
    pub blocks_: ZoneVector<*mut BasicBlock>,
    pub osr_values_: ZoneVector<*mut InitialValue>,
    pub root_constants_: ZoneMap_RootIndex_RootConstant_ptr,
    pub smi_constants_: internal_ZoneMap_b5bd3<i32, *mut SmiConstant>,
    pub tagged_index_constants_: internal_ZoneMap_b5bd3<i32, *mut TaggedIndexConstant>,
    pub int32_constants_: internal_ZoneMap_b5bd3<i32, *mut Int32Constant>,
    pub uint32_constants_: internal_ZoneMap_b5bd3<u32, *mut Uint32Constant>,
    pub intptr_constants_: internal_ZoneMap_b5bd3<isize, *mut IntPtrConstant>,
    /// Use the bits of the float as the key.
    pub float64_constants_: internal_ZoneMap_b5bd3<usize, *mut Float64Constant>,
    pub holey_float64_constants_: internal_ZoneMap_b5bd3<usize, *mut HoleyFloat64Constant>,
    pub heap_number_constants_: internal_ZoneMap_b5bd3<usize, *mut HeapConstant>,
    pub parameters_: ZoneVector<*mut ValueNode>,
    pub eager_deopt_top_frames_: ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq,
    pub lazy_deopt_top_frames_: ZoneAbslFlatHashMap_DeoptFrame_ptr_9842,
    pub inlineable_calls_: MaglevCallSiteCandidates,
    pub peelable_loops_: ZoneVector<MaglevLoopPeelInfo>,
    pub allocations_escape_map_:
        internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>,
    pub allocations_elide_map_: internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>,
    pub register_inputs_: RegListBase<crate::src::codegen::x64::register_x64::Register>,
    pub heap_constants_: internal_ZoneMap_b5bd3<HeapObjectRef, *mut HeapConstant>,
    pub trusted_constants_: internal_ZoneMap_b5bd3<HeapObjectRef, *mut TrustedConstant>,
    pub inlined_functions_: ZoneVector<OptimizedCompilationInfo_InlinedFunctionHolder>,
    pub inlining_tree_debug_info_: *mut InliningTreeDebugInfo,
    pub kna_pool_: KnownNodeAspects_KNAPool,
    pub has_recursive_calls_: bool,
    pub total_inlined_bytecode_size_: i32,
    pub total_inlined_bytecode_size_small_: i32,
    pub total_peeled_bytecode_size_: i32,
    pub total_nodes_: i32,
    pub object_ids_: u32,
    pub has_resumable_generator_: bool,
    pub may_have_unreachable_blocks_: bool,
    pub may_have_truncation_: bool,
    pub max_block_id_: u32,
    pub graph_labeller_: unique_ptr_MaglevGraphLabeller,
}

impl Graph {
    #[inline]
    pub unsafe fn New(info: *mut MaglevCompilationInfo) -> *mut Self {
        Zone::New_Graph(MaglevCompilationInfo::zone(info), info)
    }

    /// Shouldn't be used directly; public so that Zone::New can access it.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut MaglevCompilationInfo) {
        (*this).compilation_info_ = info;
        (*this).tagged_stack_slots_ = kMaxUInt32;
        (*this).untagged_stack_slots_ = kMaxUInt32;
        (*this).max_call_stack_args_ = kMaxUInt32;
        (*this).max_deopted_stack_size_ = kMaxUInt32;
        (*this).blocks_ = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        (*this).osr_values_ = ZoneVector::<*mut InitialValue>::new(Self::zone(this));
        ZoneMap_RootIndex_RootConstant_ptr::ctor(&raw mut (*this).root_constants_, Self::zone(this));
        <internal_ZoneMap_b5bd3<i32, *mut SmiConstant>>::ctor(&raw mut (*this).smi_constants_, Self::zone(this));
        <internal_ZoneMap_b5bd3<i32, *mut TaggedIndexConstant>>::ctor(
            &raw mut (*this).tagged_index_constants_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<i32, *mut Int32Constant>>::ctor(&raw mut (*this).int32_constants_, Self::zone(this));
        <internal_ZoneMap_b5bd3<u32, *mut Uint32Constant>>::ctor(&raw mut (*this).uint32_constants_, Self::zone(this));
        <internal_ZoneMap_b5bd3<isize, *mut IntPtrConstant>>::ctor(
            &raw mut (*this).intptr_constants_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<usize, *mut Float64Constant>>::ctor(
            &raw mut (*this).float64_constants_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<usize, *mut HoleyFloat64Constant>>::ctor(
            &raw mut (*this).holey_float64_constants_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<usize, *mut HeapConstant>>::ctor(
            &raw mut (*this).heap_number_constants_,
            Self::zone(this),
        );
        (*this).parameters_ = ZoneVector::<*mut ValueNode>::new(Self::zone(this));
        ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_863e6(
            &raw mut (*this).eager_deopt_top_frames_,
            Self::zone(this),
            0,
        );
        ZoneAbslFlatHashMap_DeoptFrame_ptr_9842::internal_ctor_Zone_ptr_usize_d0002(
            &raw mut (*this).lazy_deopt_top_frames_,
            Self::zone(this),
            0,
        );
        MaglevCallSiteCandidates::ctor(&raw mut (*this).inlineable_calls_, Self::zone(this));
        (*this).peelable_loops_ = ZoneVector::<MaglevLoopPeelInfo>::new(Self::zone(this));
        <internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>>::ctor(
            &raw mut (*this).allocations_escape_map_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>>::ctor(
            &raw mut (*this).allocations_elide_map_,
            Self::zone(this),
        );
        (*this).register_inputs_ = RegListBase::<crate::src::codegen::x64::register_x64::Register>::new();
        <internal_ZoneMap_b5bd3<HeapObjectRef, *mut HeapConstant>>::ctor(
            &raw mut (*this).heap_constants_,
            Self::zone(this),
        );
        <internal_ZoneMap_b5bd3<HeapObjectRef, *mut TrustedConstant>>::ctor(
            &raw mut (*this).trusted_constants_,
            Self::zone(this),
        );
        (*this).inlined_functions_ =
            ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::new(Self::zone(this));
        (*this).inlining_tree_debug_info_ = std::ptr::null_mut::<InliningTreeDebugInfo>();
        KnownNodeAspects_KNAPool::ctor(&raw mut (*this).kna_pool_, Self::zone(this));
        (*this).has_recursive_calls_ = false;
        (*this).total_inlined_bytecode_size_ = 0;
        (*this).total_inlined_bytecode_size_small_ = 0;
        (*this).total_peeled_bytecode_size_ = 0;
        (*this).total_nodes_ = 0;
        (*this).object_ids_ = 0;
        (*this).has_resumable_generator_ = false;
        (*this).may_have_unreachable_blocks_ = false;
        (*this).may_have_truncation_ = false;
        (*this).max_block_id_ = 0;
        (*this).graph_labeller_ = unique_ptr_MaglevGraphLabeller::new_157();
    }

    #[inline]
    pub unsafe fn num_blocks(this: *const Self) -> i32 {
        ZoneVector::<*mut BasicBlock>::size(&raw const (*this).blocks_) as i32
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> *mut ZoneVector<*mut BasicBlock> { &raw mut (*this).blocks_ }

    /// TODO(dmercadier): it would be nice to do better than a linear search here,
    /// for instance by storing their index in each block.
    #[inline]
    pub unsafe fn block_offset(this: *mut Self, target: *const BasicBlock) -> i32 {
        for i in 0..Self::num_blocks(this) {
            if *ZoneVector::<*mut BasicBlock>::op_index(Self::blocks(this), i as usize) as *const BasicBlock == target {
                return i;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut BasicBlock {
        ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut BasicBlock {
        ZoneVector::<*mut BasicBlock>::end_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> {
        ZoneVector::<*mut BasicBlock>::rbegin_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> {
        ZoneVector::<*mut BasicBlock>::rend_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, block: *mut BasicBlock) {
        if BasicBlock::has_id(block) {
            // The inliner adds blocks multiple times.
        } else {
            let v_1 = (*this).max_block_id_;
            (*this).max_block_id_ = v_1.wrapping_add(1);
            BasicBlock::set_id(block, v_1);
        }
        ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(&raw mut (*this).blocks_, &raw const block);
    }

    #[inline]
    pub unsafe fn AddBlocksAt(this: *mut Self, new_blocks: *mut ZoneVector<*mut BasicBlock>, index: usize) {
        for bb in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(new_blocks), ZoneVector::<*mut BasicBlock>::end(new_blocks))
        {
            let v_1 = (*this).max_block_id_;
            (*this).max_block_id_ = v_1.wrapping_add(1);
            BasicBlock::set_id(bb, v_1);
        }
        ZoneVector::<*mut BasicBlock>::internal_insert_T_T_T_332_debc1(
            &raw mut (*this).blocks_,
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).blocks_).add(index).add(1),
            ZoneVector::<*mut BasicBlock>::begin(new_blocks),
            ZoneVector::<*mut BasicBlock>::end(new_blocks),
        );
    }

    #[inline]
    pub unsafe fn set_blocks(this: *mut Self, blocks: *mut ZoneVector<*mut BasicBlock>) {
        ZoneVector::<*mut BasicBlock>::internal_op_assign_T_fa537(&raw mut (*this).blocks_, blocks);
    }

    #[inline]
    pub unsafe fn tagged_stack_slots(this: *const Self) -> u32 { (*this).tagged_stack_slots_ }

    #[inline]
    pub unsafe fn untagged_stack_slots(this: *const Self) -> u32 { (*this).untagged_stack_slots_ }

    #[inline]
    pub unsafe fn max_call_stack_args(this: *const Self) -> u32 { (*this).max_call_stack_args_ }

    #[inline]
    pub unsafe fn max_deopted_stack_size(this: *const Self) -> u32 { (*this).max_deopted_stack_size_ }

    #[inline]
    pub unsafe fn set_tagged_stack_slots(this: *mut Self, stack_slots: u32) {
        (*this).tagged_stack_slots_ = stack_slots;
    }

    #[inline]
    pub unsafe fn set_untagged_stack_slots(this: *mut Self, stack_slots: u32) {
        (*this).untagged_stack_slots_ = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args(this: *mut Self, stack_slots: u32) {
        (*this).max_call_stack_args_ = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(this: *mut Self, size: u32) { (*this).max_deopted_stack_size_ = size; }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(this: *const Self) -> i32 { (*this).total_inlined_bytecode_size_ }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size(this: *mut Self, size: i32) {
        (*this).total_inlined_bytecode_size_ = (*this).total_inlined_bytecode_size_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size_small(this: *const Self) -> i32 {
        (*this).total_inlined_bytecode_size_small_
    }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size_small(this: *mut Self, size: i32) {
        (*this).total_inlined_bytecode_size_small_ = (*this).total_inlined_bytecode_size_small_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_peeled_bytecode_size(this: *const Self) -> i32 { (*this).total_peeled_bytecode_size_ }

    #[inline]
    pub unsafe fn add_peeled_bytecode_size(this: *mut Self, size: i32) {
        (*this).total_peeled_bytecode_size_ = (*this).total_peeled_bytecode_size_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_nodes(this: *const Self) -> i32 { (*this).total_nodes_ }

    #[inline]
    pub unsafe fn increment_total_nodes(this: *mut Self) {
        (*this).total_nodes_ = (*this).total_nodes_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn heap_constants(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<HeapObjectRef, *mut HeapConstant> {
        &raw mut (*this).heap_constants_
    }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut ZoneMap_RootIndex_RootConstant_ptr { &raw mut (*this).root_constants_ }

    #[inline]
    pub unsafe fn smi(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<i32, *mut SmiConstant> {
        &raw mut (*this).smi_constants_
    }

    #[inline]
    pub unsafe fn tagged_index(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<i32, *mut TaggedIndexConstant> {
        &raw mut (*this).tagged_index_constants_
    }

    #[inline]
    pub unsafe fn int32(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<i32, *mut Int32Constant> {
        &raw mut (*this).int32_constants_
    }

    #[inline]
    pub unsafe fn uint32(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<u32, *mut Uint32Constant> {
        &raw mut (*this).uint32_constants_
    }

    #[inline]
    pub unsafe fn intptr(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<isize, *mut IntPtrConstant> {
        &raw mut (*this).intptr_constants_
    }

    #[inline]
    pub unsafe fn float64(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<usize, *mut Float64Constant> {
        &raw mut (*this).float64_constants_
    }

    #[inline]
    pub unsafe fn holey_float64(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<usize, *mut HoleyFloat64Constant> {
        &raw mut (*this).holey_float64_constants_
    }

    #[inline]
    pub unsafe fn heap_number(this: *mut Self) -> *mut internal_ZoneMap_b5bd3<usize, *mut HeapConstant> {
        &raw mut (*this).heap_number_constants_
    }

    #[inline]
    pub unsafe fn trusted_constants(
        this: *mut Self,
    ) -> *mut internal_ZoneMap_b5bd3<HeapObjectRef, *mut TrustedConstant> {
        &raw mut (*this).trusted_constants_
    }

    #[inline]
    pub unsafe fn osr_values(this: *mut Self) -> *mut ZoneVector<*mut InitialValue> { &raw mut (*this).osr_values_ }

    #[inline]
    pub unsafe fn parameters(this: *mut Self) -> *mut ZoneVector<*mut ValueNode> { &raw mut (*this).parameters_ }

    #[inline]
    pub unsafe fn inlineable_calls(this: *mut Self) -> *mut MaglevCallSiteCandidates {
        &raw mut (*this).inlineable_calls_
    }

    #[inline]
    pub unsafe fn peelable_loops(this: *mut Self) -> *mut ZoneVector<MaglevLoopPeelInfo> {
        &raw mut (*this).peelable_loops_
    }

    #[inline]
    pub unsafe fn eager_deopt_top_frames(this: *const Self) -> *const ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq {
        &raw const (*this).eager_deopt_top_frames_
    }

    #[inline]
    pub unsafe fn AddEagerTopFrame(this: *mut Self, frame: *mut DeoptFrame) {
        raw_hash_set_4141::insert_DeoptFrame_ptr_0(
            &raw mut (*this).eager_deopt_top_frames_.base.base,
            &raw const frame,
        );
    }

    #[inline]
    pub unsafe fn lazy_deopt_top_frames(this: *const Self) -> *const ZoneAbslFlatHashMap_DeoptFrame_ptr_9842 {
        &raw const (*this).lazy_deopt_top_frames_
    }

    #[inline]
    pub unsafe fn AddLazyTopFrame(
        this: *mut Self,
        mut frame: *mut DeoptFrame,
        result_location: Register,
        result_size: i32,
    ) {
        let it = raw_hash_set_687d::container_internal_find_T_3509_929b7(
            &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
            &raw const frame,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32,
            HashEq_Hash<*mut DeoptFrame>,
            HashEq_Eq<*mut DeoptFrame>,
            pair_DeoptFrame_ptr_pair_Register_i32,
            map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        >(
            &raw const it,
            &raw_hash_set_687d::end::<map_slot_type_DeoptFrame_ptr_pair_Register_i32>(
                &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
            ),
        ) {
            raw_hash_set_687d::emplace_19d2(
                &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
                &raw mut frame,
                &mut __Cr_make_pair_T_T_525_9be21::<Register, i32>(result_location, result_size),
            );
        }
    }

    #[inline]
    pub unsafe fn ClearRecordedFrames(this: *mut Self) {
        raw_hash_set_4141::container_internal_clear_e25ff(&raw mut (*this).eager_deopt_top_frames_.base.base);
        raw_hash_set_687d::container_internal_clear_96387(&raw mut (*this).lazy_deopt_top_frames_.base.base.base);
    }

    /// If the key K of the map escape, all the set allocations_escape_map[K] must
    /// also escape.
    #[inline]
    pub unsafe fn allocations_escape_map(
        this: *mut Self,
    ) -> *mut internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2> {
        &raw mut (*this).allocations_escape_map_
    }

    /// The K of the map can be elided if it hasn't escaped and all the set
    /// allocations_elide_map[K] can also be elided.
    #[inline]
    pub unsafe fn allocations_elide_map(
        this: *mut Self,
    ) -> *mut internal_ZoneMap_b5bd3<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2> {
        &raw mut (*this).allocations_elide_map_
    }

    #[inline]
    pub unsafe fn register_inputs(
        this: *mut Self,
    ) -> *mut RegListBase<crate::src::codegen::x64::register_x64::Register> {
        &raw mut (*this).register_inputs_
    }

    #[inline]
    pub unsafe fn inlined_functions(
        this: *mut Self,
    ) -> *mut ZoneVector<OptimizedCompilationInfo_InlinedFunctionHolder> {
        &raw mut (*this).inlined_functions_
    }

    #[inline]
    pub unsafe fn inlining_tree_debug_info(this: *const Self) -> *mut InliningTreeDebugInfo {
        (*this).inlining_tree_debug_info_
    }

    #[inline]
    pub unsafe fn set_inlining_tree_debug_info(this: *mut Self, tree: *mut InliningTreeDebugInfo) {
        (*this).inlining_tree_debug_info_ = tree;
    }

    #[inline]
    pub unsafe fn has_recursive_calls(this: *const Self) -> bool { (*this).has_recursive_calls_ }

    #[inline]
    pub unsafe fn set_has_recursive_calls(this: *mut Self, value: bool) { (*this).has_recursive_calls_ = value; }

    #[inline]
    pub unsafe fn is_osr(this: *const Self) -> bool {
        MaglevCompilationUnit::is_osr(MaglevCompilationInfo::toplevel_compilation_unit((*this).compilation_info_))
    }

    #[inline]
    pub unsafe fn min_maglev_stackslots_for_unoptimized_frame_size(this: *mut Self) -> u32 {
        if ZoneVector::<*mut InitialValue>::size(Self::osr_values(this)) == 0 {
            return InitialValue::stack_slot(0);
        }
        InitialValue::stack_slot_const(*ZoneVector::<*mut InitialValue>::back(Self::osr_values(this))).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn NewObjectId(this: *mut Self) -> u32 {
        let v_1 = (*this).object_ids_;
        (*this).object_ids_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn set_has_resumable_generator(this: *mut Self) { (*this).has_resumable_generator_ = true; }

    #[inline]
    pub unsafe fn has_resumable_generator(this: *const Self) -> bool { (*this).has_resumable_generator_ }

    #[inline]
    pub unsafe fn set_may_have_unreachable_blocks(this: *mut Self, value: bool) {
        (*this).may_have_unreachable_blocks_ = value;
    }

    #[inline]
    pub unsafe fn may_have_unreachable_blocks(this: *const Self) -> bool { (*this).may_have_unreachable_blocks_ }

    #[inline]
    pub unsafe fn set_may_have_truncation(this: *mut Self, value: bool) { (*this).may_have_truncation_ = value; }

    #[inline]
    pub unsafe fn may_have_truncation(this: *const Self) -> bool { (*this).may_have_truncation_ }

    #[inline]
    pub unsafe fn GetSmiConstant(this: *mut Self, constant: i32) -> *mut SmiConstant {
        Self::GetOrAddNewConstantNode_SmiConstant_i32(this, &raw mut (*this).smi_constants_, constant)
    }

    #[inline]
    pub unsafe fn GetTaggedIndexConstant(this: *mut Self, constant: i32) -> *mut TaggedIndexConstant {
        Self::GetOrAddNewConstantNode_TaggedIndexConstant_i32(this, &raw mut (*this).tagged_index_constants_, constant)
    }

    #[inline]
    pub unsafe fn GetInt32Constant(this: *mut Self, constant: i32) -> *mut Int32Constant {
        Self::GetOrAddNewConstantNode_Int32Constant_i32(this, &raw mut (*this).int32_constants_, constant)
    }

    #[inline]
    pub unsafe fn GetIntPtrConstant(this: *mut Self, constant: isize) -> *mut IntPtrConstant {
        Self::GetOrAddNewConstantNode_IntPtrConstant_isize(this, &raw mut (*this).intptr_constants_, constant)
    }

    #[inline]
    pub unsafe fn GetUint32Constant(this: *mut Self, constant: u32) -> *mut Uint32Constant {
        Self::GetOrAddNewConstantNode_Uint32Constant_u32(this, &raw mut (*this).uint32_constants_, constant)
    }

    #[inline]
    pub unsafe fn GetFloat64Constant(this: *mut Self, constant: f64) -> *mut Float64Constant {
        Self::GetFloat64Constant_Float64(this, Float64::FromBits(double_to_uint64(constant)))
    }

    #[inline]
    pub unsafe fn GetFloat64Constant_Float64(this: *mut Self, constant: Float64) -> *mut Float64Constant {
        Self::GetOrAddNewConstantNode_Float64Constant_usize(
            this,
            &raw mut (*this).float64_constants_,
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn GetHoleyFloat64Constant(this: *mut Self, constant: Float64) -> *mut HoleyFloat64Constant {
        Self::GetOrAddNewConstantNode_HoleyFloat64Constant_usize(
            this,
            &raw mut (*this).holey_float64_constants_,
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn GetRootConstant(this: *mut Self, index: RootIndex) -> *mut RootConstant {
        Self::GetOrAddNewConstantNode_RootConstant_RootIndex(this, &raw mut (*this).root_constants_, index)
    }

    #[inline]
    pub unsafe fn GetBooleanConstant(this: *mut Self, value: bool) -> *mut RootConstant {
        Self::GetRootConstant(this, if value { root_index::kTrueValue } else { root_index::kFalseValue })
    }

    #[inline]
    pub unsafe fn GetDeadValue(this: *mut Self) -> *mut DeadValue {
        let dead_value = NodeBase::New_DeadValue(Self::zone(this), 0);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*dead_value).base.base.base.base.base.base,
            );
        }
        dead_value
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { MaglevCompilationInfo::zone((*this).compilation_info_) }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevCompilationInfo::broker((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn max_block_id(this: *const Self) -> u32 { (*this).max_block_id_ }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool {
        MaglevCompilationInfo::is_tracing_enabled((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn has_graph_labeller(this: *const Self) -> bool {
        MaglevCompilationInfo::has_graph_labeller((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info_)
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).compilation_info_ }

    #[inline]
    pub unsafe fn kna_pool(this: *mut Self) -> *mut KnownNodeAspects_KNAPool { &raw mut (*this).kna_pool_ }

    #[inline]
    pub unsafe fn CreateNewConstantNode_Float64Constant_i32_usize_ref(
        this: *const Self,
        args: i32,
        args_2: *mut usize,
    ) -> *mut Float64Constant {
        let node = NodeBase::New_Float64Constant_usize_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_HeapConstant_i32_ab86(
        this: *const Self,
        args: i32,
        args_2: *mut HeapNumberRef,
    ) -> *mut HeapConstant {
        let node = NodeBase::New_HeapConstant_HeapNumberRef_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_HeapConstant_i32_7c3b(
        this: *const Self,
        args: i32,
        args_2: *mut HeapObjectRef,
    ) -> *mut HeapConstant {
        let node = NodeBase::New_HeapConstant_HeapObjectRef_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_65fa(
        this: *const Self,
        args: i32,
        args_2: *mut usize,
    ) -> *mut HoleyFloat64Constant {
        let node = NodeBase::New_HoleyFloat64Constant_usize_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_Int32Constant_i32_i32_ref(
        this: *const Self,
        args: i32,
        args_2: *mut i32,
    ) -> *mut Int32Constant {
        let node = NodeBase::New_Int32Constant_i32_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_IntPtrConstant_i32_isize_ref(
        this: *const Self,
        args: i32,
        args_2: *mut isize,
    ) -> *mut IntPtrConstant {
        let node = NodeBase::New_IntPtrConstant_isize_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_RootConstant_i32_RootIndex_ref(
        this: *const Self,
        args: i32,
        args_2: *mut RootIndex,
    ) -> *mut RootConstant {
        let node = NodeBase::New_RootConstant_RootIndex_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_SmiConstant_i32_i32_ref(
        this: *const Self,
        args: i32,
        args_2: *mut i32,
    ) -> *mut SmiConstant {
        let node = NodeBase::New_SmiConstant_i32_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_TaggedIndexConstant_i32_i32_ref(
        this: *const Self,
        args: i32,
        args_2: *mut i32,
    ) -> *mut TaggedIndexConstant {
        let node = NodeBase::New_TaggedIndexConstant_i32_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_TrustedConstant_4d83(
        this: *const Self,
        args: i32,
        args_2: *mut HeapObjectRef,
        args_3: *mut TrustedPointerTag,
    ) -> *mut TrustedConstant {
        let node = NodeBase::New_TrustedConstant_5a1c(Self::zone(this), args as usize, args_2, args_3);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn CreateNewConstantNode_Uint32Constant_i32_u32_ref(
        this: *const Self,
        args: i32,
        args_2: *mut u32,
    ) -> *mut Uint32Constant {
        let node = NodeBase::New_Uint32Constant_u32_ref(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Float64Constant_usize(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<usize, *mut Float64Constant>,
        mut constant: usize,
    ) -> *mut Float64Constant {
        let it = map_usize_29e5::find_usize_ref(container as *mut map_usize_29e5, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<usize, *mut Float64Constant, __tree_node_bafa>(
            it,
            map_usize_29e5::end(container as *mut map_usize_29e5),
        ) {
            let mut node = Self::CreateNewConstantNode_Float64Constant_i32_usize_ref(this, 0, &raw mut constant);
            map_usize_29e5::emplace_usize_ref(container as *mut map_usize_29e5, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator::<__tree_iterator_d05c>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_HeapConstant_HeapObjectRef(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<HeapObjectRef, *mut HeapConstant>,
        mut constant: HeapObjectRef,
    ) -> *mut HeapConstant {
        let it = map_HeapObjectRef_8da3::find_HeapObjectRef_ref(
            container as *mut map_HeapObjectRef_8da3,
            &raw const constant,
        );
        if __Cr_op_eq_T_T_414b9::<HeapObjectRef, *mut HeapConstant, __tree_node_47e4>(
            it,
            map_HeapObjectRef_8da3::end(container as *mut map_HeapObjectRef_8da3),
        ) {
            let mut node = Self::CreateNewConstantNode_HeapConstant_i32_7c3b(this, 0, &raw mut constant);
            map_HeapObjectRef_8da3::emplace_HeapObjectRef_ref(
                container as *mut map_HeapObjectRef_8da3,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_aebf>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_HoleyFloat64Constant_usize(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<usize, *mut HoleyFloat64Constant>,
        mut constant: usize,
    ) -> *mut HoleyFloat64Constant {
        let it = map_usize_4ac8::find_usize_ref(container as *mut map_usize_4ac8, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<usize, *mut HoleyFloat64Constant, __tree_node_6270>(
            it,
            map_usize_4ac8::end(container as *mut map_usize_4ac8),
        ) {
            let mut node = Self::CreateNewConstantNode_65fa(this, 0, &raw mut constant);
            map_usize_4ac8::emplace_usize_ref(container as *mut map_usize_4ac8, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator::<__tree_iterator_4424>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Int32Constant_i32(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<i32, *mut Int32Constant>,
        mut constant: i32,
    ) -> *mut Int32Constant {
        let it = map_i32_ae10::__Cr_find_i32_ref_c8631(container as *mut map_i32_ae10, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<i32, *mut Int32Constant, __tree_node_5666>(
            it,
            map_i32_ae10::end(container as *mut map_i32_ae10),
        ) {
            let mut node = Self::CreateNewConstantNode_Int32Constant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_ae10::__Cr_emplace_i32_ref_T_1185_53485(
                container as *mut map_i32_ae10,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_a60a>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_IntPtrConstant_isize(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<isize, *mut IntPtrConstant>,
        mut constant: isize,
    ) -> *mut IntPtrConstant {
        let it = map_isize_9533::find_isize_ref(container as *mut map_isize_9533, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<isize, *mut IntPtrConstant, __tree_node_4ae9>(
            it,
            map_isize_9533::end(container as *mut map_isize_9533),
        ) {
            let mut node = Self::CreateNewConstantNode_IntPtrConstant_i32_isize_ref(this, 0, &raw mut constant);
            map_isize_9533::emplace_isize_ref_IntPtrConstant_ptr_ref(
                container as *mut map_isize_9533,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_4a4b>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_RootConstant_RootIndex(
        this: *mut Self,
        container: *mut ZoneMap_RootIndex_RootConstant_ptr,
        mut constant: RootIndex,
    ) -> *mut RootConstant {
        let it = map_RootIndex_a9c6::find_RootIndex_ref(container as *mut map_RootIndex_a9c6, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<RootIndex, *mut RootConstant, __tree_node_44d3>(
            it,
            map_RootIndex_a9c6::end(container as *mut map_RootIndex_a9c6),
        ) {
            let mut node = Self::CreateNewConstantNode_RootConstant_i32_RootIndex_ref(this, 0, &raw mut constant);
            map_RootIndex_a9c6::emplace_RootIndex_ref_73d7(
                container as *mut map_RootIndex_a9c6,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_7fcd>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_SmiConstant_i32(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<i32, *mut SmiConstant>,
        mut constant: i32,
    ) -> *mut SmiConstant {
        let it = map_i32_62c8::__Cr_find_i32_ref_c8631(container as *mut map_i32_62c8, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<i32, *mut SmiConstant, __tree_node_24fd>(
            it,
            map_i32_62c8::end(container as *mut map_i32_62c8),
        ) {
            let mut node = Self::CreateNewConstantNode_SmiConstant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_62c8::__Cr_emplace_i32_ref_T_1185_53485(
                container as *mut map_i32_62c8,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_5d2e>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_TaggedIndexConstant_i32(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<i32, *mut TaggedIndexConstant>,
        mut constant: i32,
    ) -> *mut TaggedIndexConstant {
        let it = map_i32_5a35::__Cr_find_i32_ref_c8631(container as *mut map_i32_5a35, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<i32, *mut TaggedIndexConstant, __tree_node_8be6>(
            it,
            map_i32_5a35::end(container as *mut map_i32_5a35),
        ) {
            let mut node = Self::CreateNewConstantNode_TaggedIndexConstant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_5a35::__Cr_emplace_i32_ref_T_1185_53485(
                container as *mut map_i32_5a35,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_547e>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Uint32Constant_u32(
        this: *mut Self,
        container: *mut internal_ZoneMap_b5bd3<u32, *mut Uint32Constant>,
        mut constant: u32,
    ) -> *mut Uint32Constant {
        let it = map_u32_07c7::__Cr_find_u32_ref_f8be5(container as *mut map_u32_07c7, &raw const constant);
        if __Cr_op_eq_T_T_414b9::<u32, *mut Uint32Constant, __tree_node_36ca>(
            it,
            map_u32_07c7::end(container as *mut map_u32_07c7),
        ) {
            let mut node = Self::CreateNewConstantNode_Uint32Constant_i32_u32_ref(this, 0, &raw mut constant);
            map_u32_07c7::emplace_u32_ref_Uint32Constant_ptr_ref(
                container as *mut map_u32_07c7,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<__tree_iterator_8364>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }
}
