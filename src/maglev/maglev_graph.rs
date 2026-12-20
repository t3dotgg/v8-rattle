// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph.cc, src/maglev/maglev-graph.h

use crate::lib::map;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::functional::{LessVoid, less};
use crate::lib::iterator::{Rbegin, Rend, reverse_iterator};
use crate::lib::map::{
    EmplaceUniqueMut, MapHeapConstantUsize, MapIteratorHeapConstantUsize, MapIteratorTrustedConstant,
    MapPairZoneAllocator, MapTrustedConstant, __map_iterator, __map_value_compare,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::tree::{
    Greater_2, Less_2, TreeNodeHeapConstantUsize, TreeNodeTrustedConstant, __tree_2, __tree_iterator, __tree_node,
};
use crate::lib::utility::{CallWithLhs, __default_three_way_comparator, __lazy_compare_result, make_pair, pair};
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::logging::{cmp_eq_impl_7, unreachable, v8_fatal};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{AllocationType, MAX_UINT32};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    HeapNumberRef, HeapObjectRef, ObjectRef, OptionalScopeInfoRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_builder::MaglevCallerDetails;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    AllocateWithArgs, DeadValue, DeoptFrame, EagerDeoptInfo, Float64Constant, HeapConstant, HoleyFloat64Constant,
    InitialValue, InlinedAllocation, Int32Constant, IntPtrConstant, LazyDeoptInfo, NewWithRange, Node, NodeBase,
    RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KNAPool;
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewNode, Tracer};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    MaglevCallSiteCandidates, MaglevPeelableLoops, SmallZoneVector, ZoneAbslFlatHashMapRegister,
    ZoneAbslFlatHashSetDeoptFrame, ZoneMap, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetDeoptFrame, RawHashSetIteratorDeoptFrameFlatHashMapPolicy, RawHashSetIteratorDeoptFrameFlatHashSetPolicy,
    RawHashSetRegister, eq, ne_2,
};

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
    pub compilation_info: *mut MaglevCompilationInfo,
    pub tagged_stack_slots: u32,
    pub untagged_stack_slots: u32,
    pub max_call_stack_args: u32,
    pub max_deopted_stack_size: u32,
    pub blocks: ZoneVector<*mut BasicBlock>,
    pub osr_values: ZoneVector<*mut InitialValue>,
    pub root_constants: ZoneMap<RootIndex, *mut RootConstant>,
    pub smi_constants: ZoneMap<i32, *mut SmiConstant>,
    pub tagged_index_constants: ZoneMap<i32, *mut TaggedIndexConstant>,
    pub int32_constants: ZoneMap<i32, *mut Int32Constant>,
    pub uint32_constants: ZoneMap<u32, *mut Uint32Constant>,
    pub intptr_constants: ZoneMap<isize, *mut IntPtrConstant>,
    /// Use the bits of the float as the key.
    pub float64_constants: ZoneMap<usize, *mut Float64Constant>,
    pub holey_float64_constants: ZoneMap<usize, *mut HoleyFloat64Constant>,
    pub heap_number_constants: ZoneMap<usize, *mut HeapConstant>,
    pub parameters: ZoneVector<*mut ValueNode>,
    pub eager_deopt_top_frames: ZoneAbslFlatHashSetDeoptFrame,
    pub lazy_deopt_top_frames: ZoneAbslFlatHashMapRegister,
    pub inlineable_calls: MaglevCallSiteCandidates,
    pub peelable_loops: MaglevPeelableLoops,
    pub allocations_escape_map: ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    pub allocations_elide_map: ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    pub register_inputs: RegListBase<Register>,
    pub heap_constants: ZoneMap<HeapObjectRef, *mut HeapConstant>,
    pub trusted_constants: ZoneMap<HeapObjectRef, *mut TrustedConstant>,
    pub inlined_functions: ZoneVector<InlinedFunctionHolder>,
    pub inlining_tree_debug_info: *mut InliningTreeDebugInfo,
    pub kna_pool: KNAPool,
    pub has_recursive_calls: bool,
    pub total_inlined_bytecode_size: i32,
    pub total_inlined_bytecode_size_small: i32,
    pub total_peeled_bytecode_size: i32,
    pub total_nodes: i32,
    pub object_ids: u32,
    pub has_resumable_generator: bool,
    pub may_have_unreachable_blocks: bool,
    pub may_have_truncation: bool,
    pub max_block_id: u32,
    pub graph_labeller: unique_ptr<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>,
}

impl Graph {
    #[inline]
    pub unsafe fn make(info: *mut MaglevCompilationInfo) -> *mut Self {
        Zone::make_graph_maglev_compilation_info(MaglevCompilationInfo::zone(info), info)
    }

    /// Shouldn't be used directly; public so that Zone::New can access it.
    #[inline]
    pub unsafe fn construct(this: *mut Self, info: *mut MaglevCompilationInfo) {
        (*this).compilation_info = info;
        (*this).tagged_stack_slots = MAX_UINT32;
        (*this).untagged_stack_slots = MAX_UINT32;
        (*this).max_call_stack_args = MAX_UINT32;
        (*this).max_deopted_stack_size = MAX_UINT32;
        (*this).blocks = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        (*this).osr_values = ZoneVector::<*mut InitialValue>::new(Self::zone(this));
        <ZoneMap<RootIndex, *mut RootConstant>>::construct(&raw mut (*this).root_constants, Self::zone(this));
        <ZoneMap<i32, *mut SmiConstant>>::construct(&raw mut (*this).smi_constants, Self::zone(this));
        <ZoneMap<i32, *mut TaggedIndexConstant>>::construct(&raw mut (*this).tagged_index_constants, Self::zone(this));
        <ZoneMap<i32, *mut Int32Constant>>::construct(&raw mut (*this).int32_constants, Self::zone(this));
        <ZoneMap<u32, *mut Uint32Constant>>::construct(&raw mut (*this).uint32_constants, Self::zone(this));
        <ZoneMap<isize, *mut IntPtrConstant>>::construct(&raw mut (*this).intptr_constants, Self::zone(this));
        <ZoneMap<usize, *mut Float64Constant>>::construct(&raw mut (*this).float64_constants, Self::zone(this));
        <ZoneMap<usize, *mut HoleyFloat64Constant>>::construct(
            &raw mut (*this).holey_float64_constants,
            Self::zone(this),
        );
        <ZoneMap<usize, *mut HeapConstant>>::construct(&raw mut (*this).heap_number_constants, Self::zone(this));
        (*this).parameters = ZoneVector::<*mut ValueNode>::new(Self::zone(this));
        ZoneAbslFlatHashSetDeoptFrame::construct(&raw mut (*this).eager_deopt_top_frames, Self::zone(this), 0);
        ZoneAbslFlatHashMapRegister::construct(&raw mut (*this).lazy_deopt_top_frames, Self::zone(this), 0);
        MaglevCallSiteCandidates::construct(&raw mut (*this).inlineable_calls, Self::zone(this));
        (*this).peelable_loops = MaglevPeelableLoops::new(Self::zone(this));
        <ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>>::construct(
            &raw mut (*this).allocations_escape_map,
            Self::zone(this),
        );
        <ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>>::construct(
            &raw mut (*this).allocations_elide_map,
            Self::zone(this),
        );
        (*this).register_inputs = RegListBase::<Register>::new();
        <ZoneMap<HeapObjectRef, *mut HeapConstant>>::construct(&raw mut (*this).heap_constants, Self::zone(this));
        <ZoneMap<HeapObjectRef, *mut TrustedConstant>>::construct(&raw mut (*this).trusted_constants, Self::zone(this));
        (*this).inlined_functions = ZoneVector::<InlinedFunctionHolder>::new(Self::zone(this));
        (*this).inlining_tree_debug_info = std::ptr::null_mut::<InliningTreeDebugInfo>();
        KNAPool::construct(&raw mut (*this).kna_pool, Self::zone(this));
        (*this).has_recursive_calls = false;
        (*this).total_inlined_bytecode_size = 0;
        (*this).total_inlined_bytecode_size_small = 0;
        (*this).total_peeled_bytecode_size = 0;
        (*this).total_nodes = 0;
        (*this).object_ids = 0;
        (*this).has_resumable_generator = false;
        (*this).may_have_unreachable_blocks = false;
        (*this).may_have_truncation = false;
        (*this).max_block_id = 0;
        (*this).graph_labeller = unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::new();
    }

    #[inline]
    pub unsafe fn num_blocks(this: *const Self) -> i32 {
        ZoneVector::<*mut BasicBlock>::size(&raw const (*this).blocks) as i32
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> *mut ZoneVector<*mut BasicBlock> { &raw mut (*this).blocks }

    /// TODO(dmercadier): it would be nice to do better than a linear search here,
    /// for instance by storing their index in each block.
    #[inline]
    pub unsafe fn block_offset(this: *mut Self, target: *const BasicBlock) -> i32 {
        for i in 0..Self::num_blocks(this) {
            if *ZoneVector::<*mut BasicBlock>::index_mut(Self::blocks(this), i as usize) as *const BasicBlock == target
            {
                return i;
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut BasicBlock {
        ZoneVector::<*mut BasicBlock>::begin(&raw const (*this).blocks)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut BasicBlock {
        ZoneVector::<*mut BasicBlock>::end(&raw const (*this).blocks)
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> {
        ZoneVector::<*mut BasicBlock>::rbegin(&raw const (*this).blocks)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> {
        ZoneVector::<*mut BasicBlock>::rend(&raw const (*this).blocks)
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, block: *mut BasicBlock) {
        if BasicBlock::has_id(block) {
            // The inliner adds blocks multiple times.
        } else {
            let v = (*this).max_block_id;
            (*this).max_block_id = v.wrapping_add(1);
            BasicBlock::set_id(block, v);
        }
        ZoneVector::<*mut BasicBlock>::push_back_copy(&raw mut (*this).blocks, &raw const block);
    }

    #[inline]
    pub unsafe fn add_blocks_at(this: *mut Self, new_blocks: *mut ZoneVector<*mut BasicBlock>, index: usize) {
        for bb in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_mut(new_blocks),
            ZoneVector::<*mut BasicBlock>::end_mut(new_blocks),
        ) {
            let v = (*this).max_block_id;
            (*this).max_block_id = v.wrapping_add(1);
            BasicBlock::set_id(bb, v);
        }
        ZoneVector::<*mut BasicBlock>::insert_ptr(
            &raw mut (*this).blocks,
            ZoneVector::<*mut BasicBlock>::begin_mut(&raw mut (*this).blocks).add(index).add(1),
            ZoneVector::<*mut BasicBlock>::begin_mut(new_blocks),
            ZoneVector::<*mut BasicBlock>::end_mut(new_blocks),
        );
    }

    #[inline]
    pub unsafe fn set_blocks(this: *mut Self, blocks: *mut ZoneVector<*mut BasicBlock>) {
        ZoneVector::<*mut BasicBlock>::assign_other(&raw mut (*this).blocks, blocks);
    }

    #[inline]
    pub unsafe fn tagged_stack_slots(this: *const Self) -> u32 { (*this).tagged_stack_slots }

    #[inline]
    pub unsafe fn untagged_stack_slots(this: *const Self) -> u32 { (*this).untagged_stack_slots }

    #[inline]
    pub unsafe fn max_call_stack_args(this: *const Self) -> u32 { (*this).max_call_stack_args }

    #[inline]
    pub unsafe fn max_deopted_stack_size(this: *const Self) -> u32 { (*this).max_deopted_stack_size }

    #[inline]
    pub unsafe fn set_tagged_stack_slots(this: *mut Self, stack_slots: u32) {
        (*this).tagged_stack_slots = stack_slots;
    }

    #[inline]
    pub unsafe fn set_untagged_stack_slots(this: *mut Self, stack_slots: u32) {
        (*this).untagged_stack_slots = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args(this: *mut Self, stack_slots: u32) {
        (*this).max_call_stack_args = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(this: *mut Self, size: u32) { (*this).max_deopted_stack_size = size; }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(this: *const Self) -> i32 { (*this).total_inlined_bytecode_size }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size(this: *mut Self, size: i32) {
        (*this).total_inlined_bytecode_size = (*this).total_inlined_bytecode_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size_small(this: *const Self) -> i32 {
        (*this).total_inlined_bytecode_size_small
    }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size_small(this: *mut Self, size: i32) {
        (*this).total_inlined_bytecode_size_small = (*this).total_inlined_bytecode_size_small.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_peeled_bytecode_size(this: *const Self) -> i32 { (*this).total_peeled_bytecode_size }

    #[inline]
    pub unsafe fn add_peeled_bytecode_size(this: *mut Self, size: i32) {
        (*this).total_peeled_bytecode_size = (*this).total_peeled_bytecode_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_nodes(this: *const Self) -> i32 { (*this).total_nodes }

    #[inline]
    pub unsafe fn increment_total_nodes(this: *mut Self) { (*this).total_nodes = (*this).total_nodes.wrapping_add(1); }

    #[inline]
    pub unsafe fn heap_constants(this: *mut Self) -> *mut ZoneMap<HeapObjectRef, *mut HeapConstant> {
        &raw mut (*this).heap_constants
    }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut ZoneMap<RootIndex, *mut RootConstant> {
        &raw mut (*this).root_constants
    }

    #[inline]
    pub unsafe fn smi(this: *mut Self) -> *mut ZoneMap<i32, *mut SmiConstant> { &raw mut (*this).smi_constants }

    #[inline]
    pub unsafe fn tagged_index(this: *mut Self) -> *mut ZoneMap<i32, *mut TaggedIndexConstant> {
        &raw mut (*this).tagged_index_constants
    }

    #[inline]
    pub unsafe fn int32(this: *mut Self) -> *mut ZoneMap<i32, *mut Int32Constant> { &raw mut (*this).int32_constants }

    #[inline]
    pub unsafe fn uint32(this: *mut Self) -> *mut ZoneMap<u32, *mut Uint32Constant> {
        &raw mut (*this).uint32_constants
    }

    #[inline]
    pub unsafe fn intptr(this: *mut Self) -> *mut ZoneMap<isize, *mut IntPtrConstant> {
        &raw mut (*this).intptr_constants
    }

    #[inline]
    pub unsafe fn float64(this: *mut Self) -> *mut ZoneMap<usize, *mut Float64Constant> {
        &raw mut (*this).float64_constants
    }

    #[inline]
    pub unsafe fn holey_float64(this: *mut Self) -> *mut ZoneMap<usize, *mut HoleyFloat64Constant> {
        &raw mut (*this).holey_float64_constants
    }

    #[inline]
    pub unsafe fn heap_number(this: *mut Self) -> *mut ZoneMap<usize, *mut HeapConstant> {
        &raw mut (*this).heap_number_constants
    }

    #[inline]
    pub unsafe fn trusted_constants(this: *mut Self) -> *mut ZoneMap<HeapObjectRef, *mut TrustedConstant> {
        &raw mut (*this).trusted_constants
    }

    #[inline]
    pub unsafe fn osr_values(this: *mut Self) -> *mut ZoneVector<*mut InitialValue> { &raw mut (*this).osr_values }

    #[inline]
    pub unsafe fn parameters(this: *mut Self) -> *mut ZoneVector<*mut ValueNode> { &raw mut (*this).parameters }

    #[inline]
    pub unsafe fn inlineable_calls(this: *mut Self) -> *mut MaglevCallSiteCandidates {
        &raw mut (*this).inlineable_calls
    }

    #[inline]
    pub unsafe fn peelable_loops(this: *mut Self) -> *mut MaglevPeelableLoops { &raw mut (*this).peelable_loops }

    #[inline]
    pub unsafe fn eager_deopt_top_frames(this: *const Self) -> *const ZoneAbslFlatHashSetDeoptFrame {
        &raw const (*this).eager_deopt_top_frames
    }

    #[inline]
    pub unsafe fn add_eager_top_frame(this: *mut Self, frame: *mut DeoptFrame) {
        RawHashSetDeoptFrame::insert_value(&raw mut (*this).eager_deopt_top_frames.base.base, &raw const frame);
    }

    #[inline]
    pub unsafe fn lazy_deopt_top_frames(this: *const Self) -> *const ZoneAbslFlatHashMapRegister {
        &raw const (*this).lazy_deopt_top_frames
    }

    #[inline]
    pub unsafe fn add_lazy_top_frame(
        this: *mut Self,
        mut frame: *mut DeoptFrame,
        result_location: bytecode_register::Register,
        result_size: i32,
    ) {
        let it = RawHashSetRegister::find_mut::<
            *mut DeoptFrame,
            map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).lazy_deopt_top_frames.base.base.base, &raw const frame);
        if eq::<
            FlatHashMapPolicy<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            HashEqHash<*mut DeoptFrame>,
            HashEqEq<*mut DeoptFrame>,
            pair<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
        >(
            &raw const it,
            &RawHashSetRegister::end_mut::<map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>>(
                &raw mut (*this).lazy_deopt_top_frames.base.base.base,
            ),
        ) {
            RawHashSetRegister::emplace::<pair<bytecode_register::Register, i32>, ()>(
                &raw mut (*this).lazy_deopt_top_frames.base.base.base,
                &raw mut frame,
                &mut make_pair::<bytecode_register::Register, i32>(result_location, result_size),
            );
        }
    }

    #[inline]
    pub unsafe fn clear_recorded_frames(this: *mut Self) {
        RawHashSetDeoptFrame::clear::<true>(&raw mut (*this).eager_deopt_top_frames.base.base);
        RawHashSetRegister::clear::<false>(&raw mut (*this).lazy_deopt_top_frames.base.base.base);
    }

    /// If the key K of the map escape, all the set allocations_escape_map[K] must
    /// also escape.
    #[inline]
    pub unsafe fn allocations_escape_map(
        this: *mut Self,
    ) -> *mut ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>> {
        &raw mut (*this).allocations_escape_map
    }

    /// The K of the map can be elided if it hasn't escaped and all the set
    /// allocations_elide_map[K] can also be elided.
    #[inline]
    pub unsafe fn allocations_elide_map(
        this: *mut Self,
    ) -> *mut ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>> {
        &raw mut (*this).allocations_elide_map
    }

    #[inline]
    pub unsafe fn register_inputs(this: *mut Self) -> *mut RegListBase<Register> { &raw mut (*this).register_inputs }

    #[inline]
    pub unsafe fn inlined_functions(this: *mut Self) -> *mut ZoneVector<InlinedFunctionHolder> {
        &raw mut (*this).inlined_functions
    }

    #[inline]
    pub unsafe fn inlining_tree_debug_info(this: *const Self) -> *mut InliningTreeDebugInfo {
        (*this).inlining_tree_debug_info
    }

    #[inline]
    pub unsafe fn set_inlining_tree_debug_info(this: *mut Self, tree: *mut InliningTreeDebugInfo) {
        (*this).inlining_tree_debug_info = tree;
    }

    #[inline]
    pub unsafe fn has_recursive_calls(this: *const Self) -> bool { (*this).has_recursive_calls }

    #[inline]
    pub unsafe fn set_has_recursive_calls(this: *mut Self, value: bool) { (*this).has_recursive_calls = value; }

    #[inline]
    pub unsafe fn is_osr(this: *const Self) -> bool {
        MaglevCompilationUnit::is_osr(MaglevCompilationInfo::toplevel_compilation_unit((*this).compilation_info))
    }

    #[inline]
    pub unsafe fn min_maglev_stackslots_for_unoptimized_frame_size(this: *mut Self) -> u32 {
        if ZoneVector::<*mut InitialValue>::size(Self::osr_values(this)) == 0 {
            return InitialValue::stack_slot_with_register_index(0);
        }
        InitialValue::stack_slot(*ZoneVector::<*mut InitialValue>::back_mut(Self::osr_values(this))).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn new_object_id(this: *mut Self) -> u32 {
        let v = (*this).object_ids;
        (*this).object_ids = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn set_has_resumable_generator(this: *mut Self) { (*this).has_resumable_generator = true; }

    #[inline]
    pub unsafe fn has_resumable_generator(this: *const Self) -> bool { (*this).has_resumable_generator }

    #[inline]
    pub unsafe fn set_may_have_unreachable_blocks(this: *mut Self, value: bool) {
        (*this).may_have_unreachable_blocks = value;
    }

    #[inline]
    pub unsafe fn may_have_unreachable_blocks(this: *const Self) -> bool { (*this).may_have_unreachable_blocks }

    #[inline]
    pub unsafe fn set_may_have_truncation(this: *mut Self, value: bool) { (*this).may_have_truncation = value; }

    #[inline]
    pub unsafe fn may_have_truncation(this: *const Self) -> bool { (*this).may_have_truncation }

    #[inline]
    pub unsafe fn get_smi_constant(this: *mut Self, constant: i32) -> *mut SmiConstant {
        Self::get_or_add_new_constant_node_i32::<SmiConstant, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>(
            this,
            &raw mut (*this).smi_constants,
            constant,
        )
    }

    #[inline]
    pub unsafe fn get_tagged_index_constant(this: *mut Self, constant: i32) -> *mut TaggedIndexConstant {
        Self::get_or_add_new_constant_node_i32::<
            TaggedIndexConstant,
            { NodeBase::OPCODE_OF_TAGGED_INDEX_CONSTANT as u16 },
        >(this, &raw mut (*this).tagged_index_constants, constant)
    }

    #[inline]
    pub unsafe fn get_int32_constant(this: *mut Self, constant: i32) -> *mut Int32Constant {
        Self::get_or_add_new_constant_node::<i32, Int32Constant>(this, &raw mut (*this).int32_constants, constant)
    }

    #[inline]
    pub unsafe fn get_int_ptr_constant(this: *mut Self, constant: isize) -> *mut IntPtrConstant {
        Self::get_or_add_new_constant_node::<isize, IntPtrConstant>(this, &raw mut (*this).intptr_constants, constant)
    }

    #[inline]
    pub unsafe fn get_uint32_constant(this: *mut Self, constant: u32) -> *mut Uint32Constant {
        Self::get_or_add_new_constant_node::<u32, Uint32Constant>(this, &raw mut (*this).uint32_constants, constant)
    }

    #[inline]
    pub unsafe fn get_float64_constant(this: *mut Self, constant: f64) -> *mut Float64Constant {
        Self::get_float64_constant_float64(this, Float64::from_bits(double_to_uint64(constant)))
    }

    #[inline]
    pub unsafe fn get_float64_constant_float64(this: *mut Self, constant: Float64) -> *mut Float64Constant {
        Self::get_or_add_new_constant_node::<usize, Float64Constant>(
            this,
            &raw mut (*this).float64_constants,
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn get_holey_float64_constant(this: *mut Self, constant: Float64) -> *mut HoleyFloat64Constant {
        Self::get_or_add_new_constant_node::<usize, HoleyFloat64Constant>(
            this,
            &raw mut (*this).holey_float64_constants,
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn get_root_constant(this: *mut Self, index: RootIndex) -> *mut RootConstant {
        Self::get_or_add_new_constant_node_2::<RootIndex, RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(
            this,
            &raw mut (*this).root_constants,
            index,
        )
    }

    #[inline]
    pub unsafe fn get_boolean_constant(this: *mut Self, value: bool) -> *mut RootConstant {
        Self::get_root_constant(this, if value { RootIndex::TrueValue } else { RootIndex::FalseValue })
    }

    #[inline]
    pub unsafe fn get_dead_value(this: *mut Self) -> *mut DeadValue {
        let dead_value = NodeBase::make_usize::<DeadValue>(Self::zone(this), 0);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::register_node(
                Self::graph_labeller(this),
                &raw const (*dead_value).base.base.base.base.base.base,
            );
        }
        dead_value
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { MaglevCompilationInfo::zone((*this).compilation_info) }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevCompilationInfo::broker((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn max_block_id(this: *const Self) -> u32 { (*this).max_block_id }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool {
        MaglevCompilationInfo::is_tracing_enabled((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn has_graph_labeller(this: *const Self) -> bool {
        MaglevCompilationInfo::has_graph_labeller((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn compilation_info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).compilation_info }

    #[inline]
    pub unsafe fn kna_pool(this: *mut Self) -> *mut KNAPool { &raw mut (*this).kna_pool }

    #[inline]
    pub unsafe fn create_new_constant_node<T: Copy, NodeT: Copy>(
        this: *const Self,
        args: i32,
        args_2: *mut T,
    ) -> *mut NodeT
    where
        NodeBase: AllocateWithArgs<*mut T, NodeT, *mut T, 0>,
    {
        let node = NodeBase::make_usize_3::<*mut T, NodeT, *mut T, 0>(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::register_node(Self::graph_labeller(this), node as *const NodeBase);
        }
        if V8_FLAGS.trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(Self::compilation_info(this));
                    t.live()
                });
                TraceLogger::shl_trace_new_node(t_2.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn create_new_constant_node_2<T: Copy, NodeT: Copy, const N: u16>(
        this: *const Self,
        args: i32,
        args_2: *mut T,
    ) -> *mut NodeT
    where
        NodeT: NewWithRange<T>,
    {
        let node = NodeBase::make_usize_4::<T, NodeT, N>(Self::zone(this), args as usize, args_2);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::register_node(Self::graph_labeller(this), node as *const NodeBase);
        }
        if V8_FLAGS.trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(Self::compilation_info(this));
                    t.live()
                });
                TraceLogger::shl_trace_new_node(t_2.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }

    #[inline]
    pub unsafe fn get_or_add_new_constant_node<T: Copy, NodeT: Copy>(
        this: *mut Self,
        container: *mut ZoneMap<T, *mut NodeT>,
        mut constant: T,
    ) -> *mut NodeT
    where
        __default_three_way_comparator<T>: CallWithLhs<T, T>,
        NodeBase: AllocateWithArgs<*mut T, NodeT, *mut T, 0>,
        __tree_2<
            __value_type<T, *mut NodeT>,
            __map_value_compare<T, pair<T, *mut NodeT>, less<T>>,
            ZoneAllocator<pair<T, *mut NodeT>>,
            ZoneAllocator<__tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>,
        >: EmplaceUniqueMut<
                *mut T,
                *mut *mut NodeT,
                T,
                *mut NodeT,
                __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
                *mut T,
                *mut *mut NodeT,
            >,
    {
        let it = MapPairZoneAllocator::<
            T,
            *mut NodeT,
            less<T>,
            __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
        >::find_mut_3(
            container
                as *mut MapPairZoneAllocator<
                    T,
                    *mut NodeT,
                    less<T>,
                    __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
                >,
            &raw const constant,
        );
        if map::eq::<T, *mut NodeT, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>(it, MapPairZoneAllocator::<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>::end_mut(container as *mut MapPairZoneAllocator<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>)) {
            let mut node = Self::create_new_constant_node::<T, NodeT>(this, 0, &raw mut constant);
            MapPairZoneAllocator::<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>::emplace::<*mut T, *mut *mut NodeT, *mut T, *mut *mut NodeT>(container as *mut MapPairZoneAllocator<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator::<
            __tree_iterator<
                __value_type<T, *mut NodeT>,
                *mut __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
            >,
        >::arrow(&raw const it))
        .second
    }

    #[inline]
    pub unsafe fn get_or_add_new_constant_node_2<T: Copy, NodeT: Copy, const N: u16>(
        this: *mut Self,
        container: *mut ZoneMap<T, *mut NodeT>,
        mut constant: T,
    ) -> *mut NodeT
    where
        __lazy_compare_result<LessVoid, T>: Less_2 + Greater_2,
        NodeT: NewWithRange<T>,
        __tree_2<
            __value_type<T, *mut NodeT>,
            __map_value_compare<T, pair<T, *mut NodeT>, less<T>>,
            ZoneAllocator<pair<T, *mut NodeT>>,
            ZoneAllocator<__tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>,
        >: EmplaceUniqueMut<
                *mut T,
                *mut *mut NodeT,
                T,
                *mut NodeT,
                __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
                *mut T,
                *mut *mut NodeT,
            >,
    {
        let it = MapPairZoneAllocator::<
            T,
            *mut NodeT,
            less<T>,
            __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
        >::find_mut(
            container
                as *mut MapPairZoneAllocator<
                    T,
                    *mut NodeT,
                    less<T>,
                    __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
                >,
            &raw const constant,
        );
        if map::eq::<T, *mut NodeT, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>(it, MapPairZoneAllocator::<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>::end_mut(container as *mut MapPairZoneAllocator<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>)) {
            let mut node = Self::create_new_constant_node_2::<T, NodeT, N>(this, 0, &raw mut constant);
            MapPairZoneAllocator::<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>::emplace::<*mut T, *mut *mut NodeT, *mut T, *mut *mut NodeT>(container as *mut MapPairZoneAllocator<T, *mut NodeT, less<T>, __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>>, &raw mut constant, &raw mut node);
            return node;
        }
        (*__map_iterator::<
            __tree_iterator<
                __value_type<T, *mut NodeT>,
                *mut __tree_node<__value_type<T, *mut NodeT>, pair<T, *mut NodeT>>,
            >,
        >::arrow(&raw const it))
        .second
    }

    #[inline]
    pub unsafe fn get_or_add_new_constant_node_i32<NodeT: Copy, const N: u16>(
        this: *mut Self,
        container: *mut ZoneMap<i32, *mut NodeT>,
        mut constant: i32,
    ) -> *mut NodeT
    where
        NodeT: NewWithRange<i32>,
        __tree_2<
            __value_type<i32, *mut NodeT>,
            __map_value_compare<i32, pair<i32, *mut NodeT>, less<i32>>,
            ZoneAllocator<pair<i32, *mut NodeT>>,
            ZoneAllocator<__tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>>,
        >: EmplaceUniqueMut<
                *mut i32,
                *mut *mut NodeT,
                i32,
                *mut NodeT,
                __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
                *mut i32,
                *mut *mut NodeT,
            >,
    {
        let it = MapPairZoneAllocator::<
            i32,
            *mut NodeT,
            less<i32>,
            __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
        >::find_mut_3(
            container
                as *mut MapPairZoneAllocator<
                    i32,
                    *mut NodeT,
                    less<i32>,
                    __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
                >,
            &raw const constant,
        );
        if map::eq::<i32, *mut NodeT, __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>>(
            it,
            MapPairZoneAllocator::<
                i32,
                *mut NodeT,
                less<i32>,
                __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
            >::end_mut(
                container
                    as *mut MapPairZoneAllocator<
                        i32,
                        *mut NodeT,
                        less<i32>,
                        __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
                    >,
            ),
        ) {
            let mut node = Self::create_new_constant_node_2::<i32, NodeT, N>(this, 0, &raw mut constant);
            MapPairZoneAllocator::<
                i32,
                *mut NodeT,
                less<i32>,
                __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
            >::emplace::<*mut i32, *mut *mut NodeT, *mut i32, *mut *mut NodeT>(
                container
                    as *mut MapPairZoneAllocator<
                        i32,
                        *mut NodeT,
                        less<i32>,
                        __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
                    >,
                &raw mut constant,
                &raw mut node,
            );
            return node;
        }
        (*__map_iterator::<
            __tree_iterator<
                __value_type<i32, *mut NodeT>,
                *mut __tree_node<__value_type<i32, *mut NodeT>, pair<i32, *mut NodeT>>,
            >,
        >::arrow(&raw const it))
        .second
    }

    #[inline]
    pub unsafe fn create_new_constant_node_trusted_constant(
        this: *const Self,
        args: i32,
        args_2: *mut HeapObjectRef,
        args_3: *mut TrustedPointerTag,
    ) -> *mut TrustedConstant {
        let node = NodeBase::make_usize_usize_2::<
            *mut HeapObjectRef,
            *mut TrustedPointerTag,
            TrustedConstant,
            *mut HeapObjectRef,
            *mut TrustedPointerTag,
            0,
        >(Self::zone(this), args as usize, args_2, args_3);
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::register_node(Self::graph_labeller(this), node as *const NodeBase);
        }
        if V8_FLAGS.trace_maglev_graph_building.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(Self::compilation_info(this));
                    t.live()
                });
                TraceLogger::shl_trace_new_node(t_2.live(), &TraceNewNode { node: node as *mut Node });
            }
        }
        node
    }
}

rt::forward!(Graph as Rbegin<*const *mut BasicBlock>: rbegin(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> = Self::rbegin);
rt::forward!(Graph as Rend<*const *mut BasicBlock>: rend(this: *const Self) -> reverse_iterator<*const *mut BasicBlock> = Self::rend);

impl Graph {
    pub unsafe fn unwrap_deopt_frames(this: *mut Self) {
        let mut begin =
            RawHashSetDeoptFrame::begin_mut::<*mut DeoptFrame>(&raw mut (*this).eager_deopt_top_frames.base.base);
        let end = RawHashSetDeoptFrame::end_mut::<*mut DeoptFrame>(&raw mut (*this).eager_deopt_top_frames.base.base);
        while ne_2::<
            FlatHashSetPolicy<*mut DeoptFrame>,
            HashEqHash<*mut DeoptFrame>,
            HashEqEq<*mut DeoptFrame>,
            *mut DeoptFrame,
            *mut DeoptFrame,
        >(&raw const begin, &raw const end)
        {
            let top_frame = *RawHashSetIteratorDeoptFrameFlatHashSetPolicy::deref(&raw const begin);
            {
                rt::local!(t = EagerDeoptInfo::construct(Self::zone(this), top_frame, FeedbackSource::new()));
                EagerDeoptInfo::unwrap(t);
            }
            RawHashSetIteratorDeoptFrameFlatHashSetPolicy::inc(&raw mut begin);
        }
        let mut begin_2 = RawHashSetRegister::begin_mut::<
            map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
        >(&raw mut (*this).lazy_deopt_top_frames.base.base.base);
        let end_2 = RawHashSetRegister::end_mut::<map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>>(
            &raw mut (*this).lazy_deopt_top_frames.base.base.base,
        );
        while ne_2::<
            FlatHashMapPolicy<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            HashEqHash<*mut DeoptFrame>,
            HashEqEq<*mut DeoptFrame>,
            pair<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
            map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>,
        >(&raw const begin_2, &raw const end_2)
        {
            let pair { first: top_frame, second: result_location } =
                *RawHashSetIteratorDeoptFrameFlatHashMapPolicy::deref(&raw const begin_2);
            {
                rt::local!(
                    t_2 = LazyDeoptInfo::construct(
                        Self::zone(this),
                        top_frame,
                        result_location.first,
                        result_location.second,
                        FeedbackSource::new()
                    )
                );
                LazyDeoptInfo::unwrap(t_2);
            }
            RawHashSetIteratorDeoptFrameFlatHashMapPolicy::inc(&raw mut begin_2);
        }
    }

    pub unsafe fn get_heap_number_constant(this: *mut Self, constant: f64) -> *mut HeapConstant {
        let mut bits = Float64::with_value(constant).get_bits();
        let it = MapHeapConstantUsize::find_mut_3(&raw mut (*this).heap_number_constants.base, &raw const bits);
        if map::eq::<usize, *mut HeapConstant, TreeNodeHeapConstantUsize>(
            it,
            MapHeapConstantUsize::end_mut(&raw mut (*this).heap_number_constants.base),
        ) {
            let number =
                FactoryBase::<LocalFactory>::new_heap_number_from_bits::<{ AllocationType::Old as u8 }, LocalIsolate>(
                    LocalIsolate::factory(JSHeapBroker::local_isolate(Self::broker(this)))
                        as *mut FactoryBase<LocalFactory>,
                    bits,
                );
            let mut number_ref = make_ref_handle::<HeapNumber, HeapNumberRef>(
                Self::broker(this),
                JSHeapBroker::canonical_persistent_handle_handle::<HeapNumber>(Self::broker(this), number),
            );
            let mut node = Self::create_new_constant_node::<HeapNumberRef, HeapConstant>(this, 0, &raw mut number_ref);
            MapHeapConstantUsize::emplace::<*mut usize, *mut *mut HeapConstant, *mut usize, *mut *mut HeapConstant>(
                &raw mut (*this).heap_number_constants.base,
                &raw mut bits,
                &raw mut node,
            );
            return node;
        }
        (*MapIteratorHeapConstantUsize::arrow(&raw const it)).second
    }

    pub unsafe fn iterate_graph_and_sweep_dead_blocks(
        this: *mut Self,
        is_dead: impl Fn(*mut BasicBlock) -> bool + Copy,
    ) {
        let mut current = ZoneVector::<*mut BasicBlock>::begin_mut(&raw mut (*this).blocks);
        let mut last_non_dead = current;
        while current != ZoneVector::<*mut BasicBlock>::end_mut(&raw mut (*this).blocks) {
            if is_dead(*current) {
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
            ZoneVector::<*mut BasicBlock>::resize(
                &raw mut (*this).blocks,
                ZoneVector::<*mut BasicBlock>::size(&raw const (*this).blocks)
                    .wrapping_sub(rt::ptr_diff(current, last_non_dead) as usize),
            );
        }
    }

    /// Resolve the scope info of a context value.
    /// An empty result means we don't statically know the context's scope.
    pub unsafe fn context_may_alias(
        this: *mut Self,
        context: *mut ValueNode,
        scope_info: OptionalScopeInfoRef,
    ) -> bool {
        // TODO(verwaest): Do something better.
        true
    }

    pub unsafe fn remove_unreachable_blocks(this: *mut Self) {
        rt::object!(reachable_blocks = VectorBool::construct_with_x(Self::max_block_id(this) as usize, &false));
        rt::scoped!(
            vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
            worklist = vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::new()
        );
        let initial_bb = *ZoneVector::<*mut BasicBlock>::front_mut(Self::blocks(this));
        vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::push_back_copy(&raw mut worklist, initial_bb);
        __bit_reference::<VectorBool>::assign(
            &mut VectorBool::index_mut(reachable_blocks, BasicBlock::id(initial_bb) as usize),
            true,
        );
        while !vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::empty(&raw const worklist) {
            let current = *vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::back_mut(&raw mut worklist);
            vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::pop_back(&raw mut worklist);
            if BasicBlock::is_dead(current) {
                continue;
            }
            BasicBlock::for_each_node_and_control(current, {
                let worklist = &raw mut worklist;
                move |node: *mut NodeBase| {
                    let catch_block = NodeBase::get_live_catch_block(node);
                    if catch_block.is_null() {
                        return;
                    }
                    if BasicBlock::is_dead(catch_block) {
                        return;
                    }
                    if !VectorBool::index_mut(reachable_blocks, BasicBlock::id(catch_block) as usize).to_bool() {
                        __bit_reference::<VectorBool>::assign(
                            &mut VectorBool::index_mut(reachable_blocks, BasicBlock::id(catch_block) as usize),
                            true,
                        );
                        vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::push_back_copy(worklist, catch_block);
                    }
                }
            });
            let worklist = &raw mut worklist;
            BasicBlock::for_each_successor(current, move |succ: *mut BasicBlock| {
                if !VectorBool::index_mut(reachable_blocks, BasicBlock::id(succ) as usize).to_bool() {
                    __bit_reference::<VectorBool>::assign(
                        &mut VectorBool::index_mut(reachable_blocks, BasicBlock::id(succ) as usize),
                        true,
                    );
                    vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::push_back_copy(worklist, succ);
                }
            });
        }
        // Sweep dead blocks and remove unreachable predecessors.
        Self::iterate_graph_and_sweep_dead_blocks(this, move |bb: *mut BasicBlock| -> bool {
            if !VectorBool::index_mut(reachable_blocks, BasicBlock::id(bb) as usize).to_bool() {
                return true;
            }
            // If block doesn't have a merge state, it has only one predecessor, so
            // it must be the reachable one.
            if !BasicBlock::has_state(bb) {
                return false;
            }
            if BasicBlock::is_loop(bb)
                && !VectorBool::index_mut(
                    reachable_blocks,
                    BasicBlock::id(BasicBlock::backedge_predecessor(bb)) as usize,
                )
                .to_bool()
            {
                // If the backedge predecessor is not reachable, we can turn the loop
                // into a regular block.
                MergePointInterpreterFrameState::turn_loop_into_regular_block(BasicBlock::state(bb));
            }
            let mut i = BasicBlock::predecessor_count(bb).wrapping_sub(1);
            while i >= 0 {
                if !VectorBool::index_mut(reachable_blocks, BasicBlock::id(BasicBlock::predecessor_at(bb, i)) as usize)
                    .to_bool()
                {
                    MergePointInterpreterFrameState::remove_predecessor_at(BasicBlock::state(bb), i);
                }
                i -= 1;
            }
            false
        });
        Self::set_may_have_unreachable_blocks(this, false);
    }

    pub unsafe fn get_constant(this: *mut Self, ref_: ObjectRef) -> *mut ValueNode {
        if ObjectRef::is_smi(&raw const ref_) {
            return &raw mut (*Self::get_smi_constant(this, ObjectRef::as_smi(&raw const ref_))).base.base.base.base;
        }
        let mut constant = ObjectRef::as_heap_object(&raw const ref_);
        let mut root_index = JSHeapBroker::find_root_index(Self::broker(this), constant);
        if root_index.base.base.base.base.base.has_value() {
            return Self::get_root_constant(this, *optional::<RootIndex>::deref_mut(&raw mut root_index))
                as *mut ValueNode;
        }
        if ObjectRef::is_string(&raw const constant.base) {
            constant =
                StringRef::unpack_if_thin(&mut ObjectRef::as_string(&raw const constant.base), Self::broker(this))
                    .base
                    .base;
            root_index = JSHeapBroker::find_root_index(Self::broker(this), constant);
            if root_index.base.base.base.base.base.has_value() {
                return Self::get_root_constant(this, *optional::<RootIndex>::deref_mut(&raw mut root_index))
                    as *mut ValueNode;
            }
        }
        Self::get_or_add_new_constant_node_2::<HeapObjectRef, HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
            this,
            &raw mut (*this).heap_constants,
            ObjectRef::as_heap_object(&raw const ref_),
        ) as *mut ValueNode
    }

    pub unsafe fn get_trusted_constant(
        this: *mut Self,
        mut ref_: HeapObjectRef,
        mut tag: TrustedPointerTag,
    ) -> *mut ValueNode {
        let it = MapTrustedConstant::find_mut(&raw mut (*this).trusted_constants.base, &raw const ref_);
        if map::eq::<HeapObjectRef, *mut TrustedConstant, TreeNodeTrustedConstant>(
            it,
            MapTrustedConstant::end_mut(&raw mut (*this).trusted_constants.base),
        ) {
            let mut node = Self::create_new_constant_node_trusted_constant(this, 0, &raw mut ref_, &raw mut tag);
            MapTrustedConstant::emplace::<
                *mut HeapObjectRef,
                *mut *mut TrustedConstant,
                *mut HeapObjectRef,
                *mut *mut TrustedConstant,
            >(&raw mut (*this).trusted_constants.base, &raw mut ref_, &raw mut node);
            return &raw mut (*node).base.base.base.base;
        }
        let _cmp = cmp_eq_impl_7(TrustedConstant::tag((*MapIteratorTrustedConstant::arrow(&raw const it)).second), tag);
        rt::check!(_cmp, v8_fatal, c"it->second->tag() == tag");
        &raw mut (*(*MapIteratorTrustedConstant::arrow(&raw const it)).second).base.base.base.base
    }
}
