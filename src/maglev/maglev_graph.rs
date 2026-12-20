// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph.cc, src/maglev/maglev-graph.h

use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::codegen::reglist_base::RegListBase_Register;
use crate::src::common::globals::kMaxUInt32;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    HeapNumberRef, HeapObjectRef, ObjectRef, OptionalScopeInfoRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_HeapNumber};
use crate::src::copies::base::logging::CmpEQImpl_5d94;
use crate::src::copies::lib::__iterator::reverse_iterator::reverse_iterator_const_BasicBlock_ptr_ptr;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_MaglevGraphLabeller;
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_RootIndex};
use crate::src::copies::lib::__utility::pair::{get_0_725e, get_1_b7cb, make_pair_Register_ref_i32_ref, pair_Register_i32};
use crate::src::copies::lib::__vector::vector::__Cr_vector_BasicBlock_ptr_65289;
use crate::src::copies::lib::map::{
    __map_iterator_0f06, __map_iterator_24ac, __map_iterator_311d, __map_iterator_6750, __map_iterator_6a1d,
    __map_iterator_6d94, __map_iterator_7cb0, __map_iterator_8796, __map_iterator_8b3f, __map_iterator_9c8f,
    __map_iterator_d85a, map_HeapObjectRef_8da3, map_HeapObjectRef_9a85, map_RootIndex_a9c6, map_i32_5a35,
    map_i32_62c8, map_i32_ae10, map_isize_9533, map_u32_07c7, map_usize_1d63, map_usize_29e5, map_usize_4ac8,
    op_eq___map_iterator_0f06_ref, op_eq___map_iterator_24ac_ref, op_eq___map_iterator_311d_ref,
    op_eq___map_iterator_6750_ref, op_eq___map_iterator_6a1d_ref, op_eq___map_iterator_6d94_ref,
    op_eq___map_iterator_7cb0_ref, op_eq___map_iterator_8796_ref, op_eq___map_iterator_8b3f_ref,
    op_eq___map_iterator_9c8f_ref, op_eq___map_iterator_d85a_ref,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_fc85f, container_internal_op_ne_iterator_ref_iterator_ref_8889b,
    container_internal_op_ne_iterator_ref_iterator_ref_db529, raw_hash_set_4141, raw_hash_set_4141_iterator,
    raw_hash_set_687d, raw_hash_set_687d_iterator,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::factory_base::FactoryBase_LocalFactory;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_builder::MaglevCallerDetails;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    DeadValue, DeoptFrame, EagerDeoptInfo, Float64Constant, HeapConstant, HoleyFloat64Constant, InitialValue,
    Int32Constant, IntPtrConstant, LazyDeoptInfo, Node, NodeBase, RootConstant, SmiConstant, TaggedIndexConstant,
    TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects_KNAPool;
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewNode, Tracer};
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    MaglevCallSiteCandidates, MaglevPeelableLoops, ZoneAbslFlatHashMap_DeoptFrame_ptr_9842,
    ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq, ZoneMap_HeapObjectRef_9652, ZoneMap_HeapObjectRef_HeapConstant_ptr,
    ZoneMap_RootIndex_RootConstant_ptr, ZoneMap_c792, ZoneMap_i32_Int32Constant_ptr, ZoneMap_i32_SmiConstant_ptr,
    ZoneMap_i32_TaggedIndexConstant_ptr, ZoneMap_isize_IntPtrConstant_ptr, ZoneMap_u32_Uint32Constant_ptr,
    ZoneMap_usize_Float64Constant_ptr, ZoneMap_usize_HeapConstant_ptr, ZoneMap_usize_HoleyFloat64Constant_ptr,
    ZoneVector_InitialValue_ptr, ZoneVector_InlinedFunctionHolder, ZoneVector_InliningTreeDebugInfo_ptr,
    ZoneVector_ValueNode_ptr, internal_ZoneVector_BasicBlock_ptr_8d3f0,
};

impl Graph {
    pub unsafe fn UnwrapDeoptFrames(this: *mut Self) {
        let mut begin_1 = raw_hash_set_4141::begin(&raw mut (*this).eager_deopt_top_frames_.base.base);
        let end_1 = raw_hash_set_4141::end(&raw mut (*this).eager_deopt_top_frames_.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_8889b(&raw const begin_1, &raw const end_1) {
            let top_frame = *raw_hash_set_4141_iterator::op_deref(&raw const begin_1);
            {
                let mut t_1 = rt::room!(EagerDeoptInfo);
                EagerDeoptInfo::ctor(&raw mut t_1, Self::zone(this), top_frame, FeedbackSource::new());
                EagerDeoptInfo::Unwrap(&raw mut t_1);
            }
            raw_hash_set_4141_iterator::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = raw_hash_set_687d::begin(&raw mut (*this).lazy_deopt_top_frames_.base.base.base);
        let end_2 = raw_hash_set_687d::end(&raw mut (*this).lazy_deopt_top_frames_.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_db529(&raw const begin_2, &raw const end_2) {
            let mut parts = *raw_hash_set_687d_iterator::op_deref(&raw const begin_2);
            let top_frame: *const *mut DeoptFrame = get_0_725e(&raw mut parts);
            let result_location: *mut pair_Register_i32 = get_1_b7cb(&raw mut parts);
            {
                let mut t_2 = rt::room!(LazyDeoptInfo);
                LazyDeoptInfo::ctor(
                    &raw mut t_2,
                    Self::zone(this),
                    *top_frame,
                    (*result_location).first,
                    (*result_location).second,
                    FeedbackSource::new(),
                );
                LazyDeoptInfo::Unwrap(&raw mut t_2);
            }
            raw_hash_set_687d_iterator::op_inc(&raw mut begin_2);
        }
    }

    pub unsafe fn GetHeapNumberConstant(this: *mut Self, constant: f64) -> *mut HeapConstant {
        let mut bits: usize = Float64::new_f64(constant).get_bits();
        let it = map_usize_1d63::find(&raw mut (*this).heap_number_constants_.base, &raw const bits);
        if op_eq___map_iterator_8796_ref(it, map_usize_1d63::end(&raw mut (*this).heap_number_constants_.base)) {
            let number = FactoryBase_LocalFactory::NewHeapNumberFromBits_1(
                LocalIsolate::factory(JSHeapBroker::local_isolate(Self::broker(this))) as *mut FactoryBase_LocalFactory,
                bits,
            );
            let mut number_ref = MakeRef_HeapNumber(
                Self::broker(this),
                JSHeapBroker::CanonicalPersistentHandle_HeapNumber(Self::broker(this), number),
            );
            let mut node = Self::CreateNewConstantNode_HeapConstant_i32_ab86(this, 0, &raw mut number_ref);
            map_usize_1d63::emplace_usize_ref_HeapConstant_ptr_ref(
                &raw mut (*this).heap_number_constants_.base,
                &raw mut bits,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_8796::op_arrow(&raw const it)).second
    }

    pub unsafe fn IterateGraphAndSweepDeadBlocks_Lambda(
        this: *mut Self,
        is_dead: *mut Graph_RemoveUnreachableBlocks_Lambda_119,
    ) {
        let mut current = internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*this).blocks_);
        let mut last_non_dead = current;
        while current != internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*this).blocks_) {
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
            internal_ZoneVector_BasicBlock_ptr_8d3f0::resize(
                &raw mut (*this).blocks_,
                internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const (*this).blocks_).wrapping_sub(rt::ptr_diff(
                    current,
                    last_non_dead,
                )
                    as usize),
            );
        }
    }

    pub unsafe fn ContextMayAlias(this: *mut Self, context: *mut ValueNode, scope_info: OptionalScopeInfoRef) -> bool {
        // TODO(verwaest): Do something better.
        true
    }

    pub unsafe fn RemoveUnreachableBlocks(this: *mut Self) {
        let mut reachable_blocks = rt::room!(vector_bool);
        vector_bool::ctor_bool_ref(&raw mut reachable_blocks, Self::max_block_id(this) as usize, &false);
        let _reachable_blocks = rt::guard(&raw mut reachable_blocks);
        let mut worklist = __Cr_vector_BasicBlock_ptr_65289::new();
        let _worklist = rt::guard(&raw mut worklist);
        let initial_bb = *internal_ZoneVector_BasicBlock_ptr_8d3f0::front(Self::blocks(this));
        __Cr_vector_BasicBlock_ptr_65289::push_back(&raw mut worklist, &raw const initial_bb);
        __bit_reference_vector_bool_1::op_assign(
            &mut vector_bool::op_index(&raw mut reachable_blocks, BasicBlock::id(initial_bb) as usize),
            true,
        );
        while !__Cr_vector_BasicBlock_ptr_65289::empty(&raw const worklist) {
            let current = *__Cr_vector_BasicBlock_ptr_65289::back(&raw mut worklist);
            __Cr_vector_BasicBlock_ptr_65289::pop_back(&raw mut worklist);
            if BasicBlock::is_dead(current) {
                continue;
            }
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_7207a(
                current,
                &mut Graph_RemoveUnreachableBlocks_Lambda_101 {
                    reachable_blocks: &raw mut reachable_blocks,
                    worklist: &raw mut worklist,
                },
            );
            BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_ad017(
                current,
                &mut Graph_RemoveUnreachableBlocks_Lambda_110 {
                    reachable_blocks: &raw mut reachable_blocks,
                    worklist: &raw mut worklist,
                },
            );
        }
        // Sweep dead blocks and remove unreachable predecessors.
        Self::IterateGraphAndSweepDeadBlocks_Lambda(
            this,
            &mut Graph_RemoveUnreachableBlocks_Lambda_119 { reachable_blocks: &raw mut reachable_blocks },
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
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(catch_block) as usize),
                true,
            );
            __Cr_vector_BasicBlock_ptr_65289::push_back((*this).worklist, &raw const catch_block);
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
            __bit_reference_vector_bool_1::op_assign(
                &mut vector_bool::op_index((*this).reachable_blocks, BasicBlock::id(succ) as usize),
                true,
            );
            __Cr_vector_BasicBlock_ptr_65289::push_back((*this).worklist, &raw const succ);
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
        let mut i: i32 = BasicBlock::predecessor_count(bb).wrapping_sub(1);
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
        if root_index.base.base.base.base.base.has_value() {
            return Self::GetRootConstant(this, *optional_RootIndex::op_deref(&raw mut root_index)) as *mut ValueNode;
        }
        if ObjectRef::IsString(&raw const constant.base) {
            constant = StringRef::UnpackIfThin(&mut ObjectRef::AsString(&raw const constant.base), Self::broker(this))
                .base
                .base;
            root_index = JSHeapBroker::FindRootIndex(Self::broker(this), constant);
            if root_index.base.base.base.base.base.has_value() {
                return Self::GetRootConstant(this, *optional_RootIndex::op_deref(&raw mut root_index))
                    as *mut ValueNode;
            }
        }
        &raw mut (*Self::GetOrAddNewConstantNode_HeapConstant_HeapObjectRef(
            this,
            &raw mut (*this).heap_constants_,
            ObjectRef::AsHeapObject(&raw const ref_),
        ))
        .base
        .base
        .base
        .base
    }

    pub unsafe fn GetTrustedConstant(
        this: *mut Self,
        mut ref_: HeapObjectRef,
        mut tag: TrustedPointerTag,
    ) -> *mut ValueNode {
        let it = map_HeapObjectRef_9a85::find(&raw mut (*this).trusted_constants_.base, &raw const ref_);
        if op_eq___map_iterator_7cb0_ref(it, map_HeapObjectRef_9a85::end(&raw mut (*this).trusted_constants_.base)) {
            let mut node = Self::CreateNewConstantNode_TrustedConstant_4d83(this, 0, &raw mut ref_, &raw mut tag);
            map_HeapObjectRef_9a85::emplace_998f(
                &raw mut (*this).trusted_constants_.base,
                &raw mut ref_,
                &raw mut node,
            );
            return &raw mut (*node).base.base.base.base;
        }
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_5d94(TrustedConstant::tag((*__map_iterator_7cb0::op_arrow(&raw const it)).second), tag);
        rt::check!(_cmp, V8_Fatal, c"it->second->tag() == tag");
        &raw mut (*(*__map_iterator_7cb0::op_arrow(&raw const it)).second).base.base.base.base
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
    pub children: ZoneVector_InliningTreeDebugInfo_ptr,
}

impl InliningTreeDebugInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, shared: SharedFunctionInfoRef, details: *mut MaglevCallerDetails) -> Self {
        Self { shared, details, budget: 0, order: 0, children: ZoneVector_InliningTreeDebugInfo_ptr::new(zone) }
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
    pub blocks_: internal_ZoneVector_BasicBlock_ptr_8d3f0,
    pub osr_values_: ZoneVector_InitialValue_ptr,
    pub root_constants_: ZoneMap_RootIndex_RootConstant_ptr,
    pub smi_constants_: ZoneMap_i32_SmiConstant_ptr,
    pub tagged_index_constants_: ZoneMap_i32_TaggedIndexConstant_ptr,
    pub int32_constants_: ZoneMap_i32_Int32Constant_ptr,
    pub uint32_constants_: ZoneMap_u32_Uint32Constant_ptr,
    pub intptr_constants_: ZoneMap_isize_IntPtrConstant_ptr,
    // Use the bits of the float as the key.
    pub float64_constants_: ZoneMap_usize_Float64Constant_ptr,
    pub holey_float64_constants_: ZoneMap_usize_HoleyFloat64Constant_ptr,
    pub heap_number_constants_: ZoneMap_usize_HeapConstant_ptr,
    pub parameters_: ZoneVector_ValueNode_ptr,
    pub eager_deopt_top_frames_: ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq,
    pub lazy_deopt_top_frames_: ZoneAbslFlatHashMap_DeoptFrame_ptr_9842,
    pub inlineable_calls_: MaglevCallSiteCandidates,
    pub peelable_loops_: MaglevPeelableLoops,
    pub allocations_escape_map_: ZoneMap_c792,
    pub allocations_elide_map_: ZoneMap_c792,
    pub register_inputs_: RegListBase_Register,
    pub heap_constants_: ZoneMap_HeapObjectRef_HeapConstant_ptr,
    pub trusted_constants_: ZoneMap_HeapObjectRef_9652,
    pub inlined_functions_: ZoneVector_InlinedFunctionHolder,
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
    pub unsafe fn New(mut info: *mut MaglevCompilationInfo) -> *mut Self {
        Zone::New_Graph_ae3d(MaglevCompilationInfo::zone(info), &raw mut info)
    }

    // Shouldn't be used directly; public so that Zone::New can access it.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut MaglevCompilationInfo) {
        (*this).compilation_info_ = info;
        (*this).tagged_stack_slots_ = kMaxUInt32;
        (*this).untagged_stack_slots_ = kMaxUInt32;
        (*this).max_call_stack_args_ = kMaxUInt32;
        (*this).max_deopted_stack_size_ = kMaxUInt32;
        (*this).blocks_ = internal_ZoneVector_BasicBlock_ptr_8d3f0::new(Self::zone(this));
        (*this).osr_values_ = ZoneVector_InitialValue_ptr::new(Self::zone(this));
        ZoneMap_RootIndex_RootConstant_ptr::ctor(&raw mut (*this).root_constants_, Self::zone(this));
        ZoneMap_i32_SmiConstant_ptr::ctor(&raw mut (*this).smi_constants_, Self::zone(this));
        ZoneMap_i32_TaggedIndexConstant_ptr::ctor(&raw mut (*this).tagged_index_constants_, Self::zone(this));
        ZoneMap_i32_Int32Constant_ptr::ctor(&raw mut (*this).int32_constants_, Self::zone(this));
        ZoneMap_u32_Uint32Constant_ptr::ctor(&raw mut (*this).uint32_constants_, Self::zone(this));
        ZoneMap_isize_IntPtrConstant_ptr::ctor(&raw mut (*this).intptr_constants_, Self::zone(this));
        ZoneMap_usize_Float64Constant_ptr::ctor(&raw mut (*this).float64_constants_, Self::zone(this));
        ZoneMap_usize_HoleyFloat64Constant_ptr::ctor(&raw mut (*this).holey_float64_constants_, Self::zone(this));
        ZoneMap_usize_HeapConstant_ptr::ctor(&raw mut (*this).heap_number_constants_, Self::zone(this));
        (*this).parameters_ = ZoneVector_ValueNode_ptr::new(Self::zone(this));
        ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq::ctor(&raw mut (*this).eager_deopt_top_frames_, Self::zone(this), 0);
        ZoneAbslFlatHashMap_DeoptFrame_ptr_9842::ctor(&raw mut (*this).lazy_deopt_top_frames_, Self::zone(this), 0);
        MaglevCallSiteCandidates::ctor(&raw mut (*this).inlineable_calls_, Self::zone(this));
        (*this).peelable_loops_ = MaglevPeelableLoops::new(Self::zone(this));
        ZoneMap_c792::ctor(&raw mut (*this).allocations_escape_map_, Self::zone(this));
        ZoneMap_c792::ctor(&raw mut (*this).allocations_elide_map_, Self::zone(this));
        (*this).register_inputs_ = RegListBase_Register::new();
        ZoneMap_HeapObjectRef_HeapConstant_ptr::ctor(&raw mut (*this).heap_constants_, Self::zone(this));
        ZoneMap_HeapObjectRef_9652::ctor(&raw mut (*this).trusted_constants_, Self::zone(this));
        (*this).inlined_functions_ = ZoneVector_InlinedFunctionHolder::new(Self::zone(this));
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
        (*this).graph_labeller_ = unique_ptr_MaglevGraphLabeller::new_83bc();
    }

    #[inline]
    pub unsafe fn num_blocks(this: *const Self) -> i32 {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const (*this).blocks_) as i32
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 { &raw mut (*this).blocks_ }

    // TODO(dmercadier): it would be nice to do better than a linear search here,
    // for instance by storing their index in each block.
    #[inline]
    pub unsafe fn block_offset(this: *mut Self, target: *const BasicBlock) -> i32 {
        for i in 0..Self::num_blocks(this) {
            if *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Self::blocks(this), i as usize) as *const BasicBlock
                == target
            {
                return i;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut BasicBlock {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut BasicBlock {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_const_BasicBlock_ptr_ptr {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::rbegin_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_const_BasicBlock_ptr_ptr {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::rend_const(&raw const (*this).blocks_)
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_id(block) {
            let v_1 = (*this).max_block_id_;
            (*this).max_block_id_ = v_1.wrapping_add(1);
            BasicBlock::set_id(block, v_1);
        }
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const block);
    }

    #[inline]
    pub unsafe fn AddBlocksAt(
        this: *mut Self,
        new_blocks: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0,
        index: usize,
    ) {
        for bb in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(new_blocks),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(new_blocks),
        ) {
            let v_1 = (*this).max_block_id_;
            (*this).max_block_id_ = v_1.wrapping_add(1);
            BasicBlock::set_id(bb, v_1);
        }
        internal_ZoneVector_BasicBlock_ptr_8d3f0::insert_6e33(
            &raw mut (*this).blocks_,
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*this).blocks_).add(index).add(1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(new_blocks),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(new_blocks),
        );
    }

    #[inline]
    pub unsafe fn set_blocks(this: *mut Self, blocks: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0) {
        internal_ZoneVector_BasicBlock_ptr_8d3f0::internal_op_assign_ZoneVector_BasicBlock_ptr_ref_2714f(
            &raw mut (*this).blocks_,
            blocks,
        );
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
    pub unsafe fn heap_constants(this: *mut Self) -> *mut ZoneMap_HeapObjectRef_HeapConstant_ptr {
        &raw mut (*this).heap_constants_
    }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut ZoneMap_RootIndex_RootConstant_ptr { &raw mut (*this).root_constants_ }

    #[inline]
    pub unsafe fn smi(this: *mut Self) -> *mut ZoneMap_i32_SmiConstant_ptr { &raw mut (*this).smi_constants_ }

    #[inline]
    pub unsafe fn tagged_index(this: *mut Self) -> *mut ZoneMap_i32_TaggedIndexConstant_ptr {
        &raw mut (*this).tagged_index_constants_
    }

    #[inline]
    pub unsafe fn int32(this: *mut Self) -> *mut ZoneMap_i32_Int32Constant_ptr { &raw mut (*this).int32_constants_ }

    #[inline]
    pub unsafe fn uint32(this: *mut Self) -> *mut ZoneMap_u32_Uint32Constant_ptr { &raw mut (*this).uint32_constants_ }

    #[inline]
    pub unsafe fn intptr(this: *mut Self) -> *mut ZoneMap_isize_IntPtrConstant_ptr {
        &raw mut (*this).intptr_constants_
    }

    #[inline]
    pub unsafe fn float64(this: *mut Self) -> *mut ZoneMap_usize_Float64Constant_ptr {
        &raw mut (*this).float64_constants_
    }

    #[inline]
    pub unsafe fn holey_float64(this: *mut Self) -> *mut ZoneMap_usize_HoleyFloat64Constant_ptr {
        &raw mut (*this).holey_float64_constants_
    }

    #[inline]
    pub unsafe fn heap_number(this: *mut Self) -> *mut ZoneMap_usize_HeapConstant_ptr {
        &raw mut (*this).heap_number_constants_
    }

    #[inline]
    pub unsafe fn trusted_constants(this: *mut Self) -> *mut ZoneMap_HeapObjectRef_9652 {
        &raw mut (*this).trusted_constants_
    }

    #[inline]
    pub unsafe fn osr_values(this: *mut Self) -> *mut ZoneVector_InitialValue_ptr { &raw mut (*this).osr_values_ }

    #[inline]
    pub unsafe fn parameters(this: *mut Self) -> *mut ZoneVector_ValueNode_ptr { &raw mut (*this).parameters_ }

    #[inline]
    pub unsafe fn inlineable_calls(this: *mut Self) -> *mut MaglevCallSiteCandidates {
        &raw mut (*this).inlineable_calls_
    }

    #[inline]
    pub unsafe fn peelable_loops(this: *mut Self) -> *mut MaglevPeelableLoops { &raw mut (*this).peelable_loops_ }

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
        let it = raw_hash_set_687d::find_DeoptFrame_ptr(
            &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
            &raw const frame,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_fc85f(
            &raw const it,
            &raw_hash_set_687d::end(&raw mut (*this).lazy_deopt_top_frames_.base.base.base),
        ) {
            raw_hash_set_687d::emplace_19d2(
                &raw mut (*this).lazy_deopt_top_frames_.base.base.base,
                &raw mut frame,
                &mut make_pair_Register_ref_i32_ref(result_location, result_size),
            );
        }
    }

    #[inline]
    pub unsafe fn ClearRecordedFrames(this: *mut Self) {
        raw_hash_set_4141::clear(&raw mut (*this).eager_deopt_top_frames_.base.base);
        raw_hash_set_687d::clear(&raw mut (*this).lazy_deopt_top_frames_.base.base.base);
    }

    // If the key K of the map escape, all the set allocations_escape_map[K] must
    // also escape.
    #[inline]
    pub unsafe fn allocations_escape_map(this: *mut Self) -> *mut ZoneMap_c792 {
        &raw mut (*this).allocations_escape_map_
    }

    // The K of the map can be elided if it hasn't escaped and all the set
    // allocations_elide_map[K] can also be elided.
    #[inline]
    pub unsafe fn allocations_elide_map(this: *mut Self) -> *mut ZoneMap_c792 {
        &raw mut (*this).allocations_elide_map_
    }

    #[inline]
    pub unsafe fn register_inputs(this: *mut Self) -> *mut RegListBase_Register { &raw mut (*this).register_inputs_ }

    #[inline]
    pub unsafe fn inlined_functions(this: *mut Self) -> *mut ZoneVector_InlinedFunctionHolder {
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
        if ZoneVector_InitialValue_ptr::size(Self::osr_values(this)) == 0 {
            return InitialValue::stack_slot(0);
        }
        InitialValue::stack_slot_const(*ZoneVector_InitialValue_ptr::back(Self::osr_values(this))).wrapping_add(1)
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), &raw const (*node).base.base);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node })
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), &raw const (*node).base.base);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node })
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(
                Self::graph_labeller(this),
                &raw const (*node).base.base.base.base.base.base,
            );
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(
                    t_1.live(),
                    &TraceNewNode { node: &raw mut (*node).base.base.base.base.base },
                )
            };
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
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), &raw const (*node).base.base);
        }
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Self::compilation_info(this));
                    t_2.live()
                });
                TraceLogger::op_shl_TraceNewNode_ref(t_1.live(), &TraceNewNode { node: node as *mut Node })
            };
        }
        node
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Float64Constant_usize(
        this: *mut Self,
        container: *mut ZoneMap_usize_Float64Constant_ptr,
        mut constant: usize,
    ) -> *mut Float64Constant {
        let it = map_usize_29e5::find(container as *mut map_usize_29e5, &raw const constant);
        if op_eq___map_iterator_311d_ref(it, map_usize_29e5::end(container as *mut map_usize_29e5)) {
            let mut node = Self::CreateNewConstantNode_Float64Constant_i32_usize_ref(this, 0, &raw mut constant);
            map_usize_29e5::emplace_usize_ref_2912(container as *mut map_usize_29e5, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator_311d::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_HeapConstant_HeapObjectRef(
        this: *mut Self,
        container: *mut ZoneMap_HeapObjectRef_HeapConstant_ptr,
        mut constant: HeapObjectRef,
    ) -> *mut HeapConstant {
        let it = map_HeapObjectRef_8da3::find(container as *mut map_HeapObjectRef_8da3, &raw const constant);
        if op_eq___map_iterator_6d94_ref(it, map_HeapObjectRef_8da3::end(container as *mut map_HeapObjectRef_8da3)) {
            let mut node = Self::CreateNewConstantNode_HeapConstant_i32_7c3b(this, 0, &raw mut constant);
            map_HeapObjectRef_8da3::emplace_d77b(
                container as *mut map_HeapObjectRef_8da3,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_6d94::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_HoleyFloat64Constant_usize(
        this: *mut Self,
        container: *mut ZoneMap_usize_HoleyFloat64Constant_ptr,
        mut constant: usize,
    ) -> *mut HoleyFloat64Constant {
        let it = map_usize_4ac8::find(container as *mut map_usize_4ac8, &raw const constant);
        if op_eq___map_iterator_24ac_ref(it, map_usize_4ac8::end(container as *mut map_usize_4ac8)) {
            let mut node = Self::CreateNewConstantNode_65fa(this, 0, &raw mut constant);
            map_usize_4ac8::emplace_usize_ref_dd72(container as *mut map_usize_4ac8, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator_24ac::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Int32Constant_i32(
        this: *mut Self,
        container: *mut ZoneMap_i32_Int32Constant_ptr,
        mut constant: i32,
    ) -> *mut Int32Constant {
        let it = map_i32_ae10::find(container as *mut map_i32_ae10, &raw const constant);
        if op_eq___map_iterator_0f06_ref(it, map_i32_ae10::end(container as *mut map_i32_ae10)) {
            let mut node = Self::CreateNewConstantNode_Int32Constant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_ae10::emplace_i32_ref_Int32Constant_ptr_ref(
                container as *mut map_i32_ae10,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_0f06::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_IntPtrConstant_isize(
        this: *mut Self,
        container: *mut ZoneMap_isize_IntPtrConstant_ptr,
        mut constant: isize,
    ) -> *mut IntPtrConstant {
        let it = map_isize_9533::find(container as *mut map_isize_9533, &raw const constant);
        if op_eq___map_iterator_8b3f_ref(it, map_isize_9533::end(container as *mut map_isize_9533)) {
            let mut node = Self::CreateNewConstantNode_IntPtrConstant_i32_isize_ref(this, 0, &raw mut constant);
            map_isize_9533::emplace_isize_ref_IntPtrConstant_ptr_ref(
                container as *mut map_isize_9533,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_8b3f::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_RootConstant_RootIndex(
        this: *mut Self,
        container: *mut ZoneMap_RootIndex_RootConstant_ptr,
        mut constant: RootIndex,
    ) -> *mut RootConstant {
        let it = map_RootIndex_a9c6::find(container as *mut map_RootIndex_a9c6, &raw const constant);
        if op_eq___map_iterator_d85a_ref(it, map_RootIndex_a9c6::end(container as *mut map_RootIndex_a9c6)) {
            let mut node = Self::CreateNewConstantNode_RootConstant_i32_RootIndex_ref(this, 0, &raw mut constant);
            map_RootIndex_a9c6::emplace_RootIndex_ref_73d7(
                container as *mut map_RootIndex_a9c6,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_d85a::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_SmiConstant_i32(
        this: *mut Self,
        container: *mut ZoneMap_i32_SmiConstant_ptr,
        mut constant: i32,
    ) -> *mut SmiConstant {
        let it = map_i32_62c8::find(container as *mut map_i32_62c8, &raw const constant);
        if op_eq___map_iterator_9c8f_ref(it, map_i32_62c8::end(container as *mut map_i32_62c8)) {
            let mut node = Self::CreateNewConstantNode_SmiConstant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_62c8::emplace_i32_ref_SmiConstant_ptr_ref(
                container as *mut map_i32_62c8,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_9c8f::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_TaggedIndexConstant_i32(
        this: *mut Self,
        container: *mut ZoneMap_i32_TaggedIndexConstant_ptr,
        mut constant: i32,
    ) -> *mut TaggedIndexConstant {
        let it = map_i32_5a35::find(container as *mut map_i32_5a35, &raw const constant);
        if op_eq___map_iterator_6a1d_ref(it, map_i32_5a35::end(container as *mut map_i32_5a35)) {
            let mut node = Self::CreateNewConstantNode_TaggedIndexConstant_i32_i32_ref(this, 0, &raw mut constant);
            map_i32_5a35::emplace_i32_ref_24b2(container as *mut map_i32_5a35, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator_6a1d::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn GetOrAddNewConstantNode_Uint32Constant_u32(
        this: *mut Self,
        container: *mut ZoneMap_u32_Uint32Constant_ptr,
        mut constant: u32,
    ) -> *mut Uint32Constant {
        let it = map_u32_07c7::find(container as *mut map_u32_07c7, &raw const constant);
        if op_eq___map_iterator_6750_ref(it, map_u32_07c7::end(container as *mut map_u32_07c7)) {
            let mut node = Self::CreateNewConstantNode_Uint32Constant_i32_u32_ref(this, 0, &raw mut constant);
            map_u32_07c7::emplace_u32_ref_Uint32Constant_ptr_ref(
                container as *mut map_u32_07c7,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator_6750::op_arrow(&raw const it)).second
    }
}
