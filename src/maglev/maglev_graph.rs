// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph.cc, src/maglev/maglev-graph.h

use crate::lib::map;
use crate::lib::functional::less;
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{allocator, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::tree::{FindEqualAstRawString, __tree_2, __tree_node, __tree_node_destructor};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::opaque::__value_type;
use crate::src::base::iterator::New;
use crate::src::base::logging::unreachable;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{AllocationType, MAX_UINT32};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    HeapNumberRef, HeapObjectRef, ObjectRef, OptionalScopeInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_builder::MaglevCallerDetails;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{
    DeadValue, DeoptFrame, EagerDeoptInfo, Float64Constant, HeapConstant, HoleyFloat64Constant, InitialValue,
    InlinedAllocation, Int32Constant, IntPtrConstant, LazyDeoptInfo, NodeBase, RootConstant, SmiConstant,
    TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KNAPool;
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewNode, Tracer};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{
    MaglevCallSiteCandidates, MaglevPeelableLoops, SmallZoneVector, ZoneAbslFlatHashMapRegister,
    ZoneAbslFlatHashSetDeoptFrame, ZoneAbslFlatHashSetVirtualObject, ZoneMap, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetDeoptFrame, RawHashSetRegister, RawHashSetVirtualObject, eq, ne,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCallSiteInfoCompare {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelInfo {
    pub unit: Ptr<MaglevCompilationUnit>,
    pub loop_header_offset: i32,
    pub bytecode_size: i32,
    pub header: Ptr<BasicBlock>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningTreeDebugInfo {
    pub shared: SharedFunctionInfoRef,
    pub details: Ptr<MaglevCallerDetails>,
    pub budget: i32,
    pub order: i32,
    pub children: ZoneVector<Ptr<InliningTreeDebugInfo>>,
}

impl InliningTreeDebugInfo {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, shared: SharedFunctionInfoRef, details: Ptr<MaglevCallerDetails>) -> Self {
        Self { shared, details, budget: 0, order: 0, children: ZoneVector::new(zone) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub compilation_info: Ptr<MaglevCompilationInfo>,
    pub tagged_stack_slots: u32,
    pub untagged_stack_slots: u32,
    pub max_call_stack_args: u32,
    pub max_deopted_stack_size: u32,
    pub blocks: ZoneVector<Ptr<BasicBlock>>,
    pub osr_values: ZoneVector<Ptr<InitialValue>>,
    pub root_constants: ZoneMap<RootIndex, Ptr<RootConstant>>,
    pub smi_constants: ZoneMap<i32, Ptr<SmiConstant>>,
    pub tagged_index_constants: ZoneMap<i32, Ptr<TaggedIndexConstant>>,
    pub int32_constants: ZoneMap<i32, Ptr<Int32Constant>>,
    pub uint32_constants: ZoneMap<u32, Ptr<Uint32Constant>>,
    pub intptr_constants: ZoneMap<isize, Ptr<IntPtrConstant>>,
    /// Use the bits of the float as the key.
    pub float64_constants: ZoneMap<usize, Ptr<Float64Constant>>,
    pub holey_float64_constants: ZoneMap<usize, Ptr<HoleyFloat64Constant>>,
    pub heap_number_constants: ZoneMap<usize, Ptr<HeapConstant>>,
    pub parameters: ZoneVector<Ptr<ValueNode>>,
    pub eager_deopt_top_frames: ZoneAbslFlatHashSetDeoptFrame,
    pub lazy_deopt_top_frames: ZoneAbslFlatHashMapRegister,
    pub inlineable_calls: MaglevCallSiteCandidates,
    pub peelable_loops: MaglevPeelableLoops,
    pub allocations_escape_map: ZoneMap<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    pub allocations_elide_map: ZoneMap<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    pub register_inputs: RegListBase<Register>,
    pub heap_constants: ZoneMap<HeapObjectRef, Ptr<HeapConstant>>,
    pub trusted_constants: ZoneMap<HeapObjectRef, Ptr<TrustedConstant>>,
    pub inlined_functions: ZoneVector<InlinedFunctionHolder>,
    pub inlining_tree_debug_info: Ptr<InliningTreeDebugInfo>,
    pub kna_pool: KNAPool,
    pub has_recursive_calls: bool,
    pub total_inlined_bytecode_size: i32,
    pub total_inlined_bytecode_size_small: i32,
    pub total_peeled_bytecode_size: i32,
    pub total_nodes: i32,
    pub object_ids: u32,
    pub has_resumable_generator: bool,
    pub has_arguments_elements: bool,
    pub may_have_unreachable_blocks: bool,
    pub may_have_truncation: bool,
    pub max_block_id: u32,
    pub graph_labeller: unique_ptr<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>,
}

impl Graph {
    #[inline]
    pub unsafe fn make(info: Ptr<MaglevCompilationInfo>) -> Ptr<Self> {
        info.zone().make_graph_maglev_compilation_info(info)
    }

    /// Shouldn't be used directly; public so that Zone::New can access it.
    #[inline]
    pub unsafe fn construct(&self, info: Ptr<MaglevCompilationInfo>) {
        self.m().compilation_info = info;
        self.m().tagged_stack_slots = MAX_UINT32;
        self.m().untagged_stack_slots = MAX_UINT32;
        self.m().max_call_stack_args = MAX_UINT32;
        self.m().max_deopted_stack_size = MAX_UINT32;
        self.m().blocks = ZoneVector::<Ptr<BasicBlock>>::new(self.zone());
        self.m().osr_values = ZoneVector::<Ptr<InitialValue>>::new(self.zone());
        self.root_constants.construct(self.zone());
        self.smi_constants.construct(self.zone());
        self.tagged_index_constants.construct(self.zone());
        self.int32_constants.construct(self.zone());
        self.uint32_constants.construct(self.zone());
        self.intptr_constants.construct(self.zone());
        self.float64_constants.construct(self.zone());
        self.holey_float64_constants.construct(self.zone());
        self.heap_number_constants.construct(self.zone());
        self.m().parameters = ZoneVector::<Ptr<ValueNode>>::new(self.zone());
        self.eager_deopt_top_frames.construct(self.zone(), 0);
        self.lazy_deopt_top_frames.construct(self.zone(), 0);
        self.inlineable_calls.construct(self.zone());
        self.m().peelable_loops = MaglevPeelableLoops::new(self.zone());
        self.allocations_escape_map.construct(self.zone());
        self.allocations_elide_map.construct(self.zone());
        self.m().register_inputs = RegListBase::<Register>::new();
        self.heap_constants.construct(self.zone());
        self.trusted_constants.construct(self.zone());
        self.m().inlined_functions = ZoneVector::<InlinedFunctionHolder>::new(self.zone());
        self.m().inlining_tree_debug_info = Ptr::null();
        self.kna_pool.construct(self.zone());
        self.m().has_recursive_calls = false;
        self.m().total_inlined_bytecode_size = 0;
        self.m().total_inlined_bytecode_size_small = 0;
        self.m().total_peeled_bytecode_size = 0;
        self.m().total_nodes = 0;
        self.m().object_ids = 0;
        self.m().has_resumable_generator = false;
        self.m().has_arguments_elements = false;
        self.m().may_have_unreachable_blocks = false;
        self.m().may_have_truncation = false;
        self.m().max_block_id = 0;
        self.m().graph_labeller = unique_ptr::<MaglevGraphLabeller, default_delete<MaglevGraphLabeller>>::new();
    }

    #[inline]
    pub unsafe fn num_blocks(&self) -> i32 { self.blocks.size() as i32 }

    #[inline]
    pub unsafe fn blocks(&self) -> Ptr<ZoneVector<Ptr<BasicBlock>>> { self.blocks.p() }

    /// TODO(dmercadier): it would be nice to do better than a linear search here,
    /// for instance by storing their index in each block.
    #[inline]
    pub unsafe fn block_offset(&self, target: Ptr<BasicBlock>) -> i32 {
        for i in 0..self.num_blocks() {
            if *self.blocks().index_mut(i as usize) == target {
                return i;
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<Ptr<BasicBlock>> { self.blocks.begin() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Ptr<BasicBlock>> { self.blocks.end() }

    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> { self.blocks.rbegin() }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> { self.blocks.rend() }

    #[inline]
    pub unsafe fn add(&self, block: Ptr<BasicBlock>) {
        if block.has_id() {
            // The inliner adds blocks multiple times.
            // DCHECK(v8_flags.maglev_non_eager_inlining || v8_flags.turbolev_non_eager_inlining);
        } else {
            block.set_id({
                let v = self.max_block_id;
                self.m().max_block_id = v.wrapping_add(1);
                v
            });
        }
        self.blocks.push_back_copy(block.p());
    }

    #[inline]
    pub unsafe fn add_blocks_at(&self, new_blocks: Ptr<ZoneVector<Ptr<BasicBlock>>>, index: usize) {
        for bb in rt::values(new_blocks.begin_mut(), new_blocks.end_mut()) {
            bb.set_id({
                let v = self.max_block_id;
                self.m().max_block_id = v.wrapping_add(1);
                v
            });
        }
        self.blocks.insert(self.blocks.begin_mut().add(index).add(1), new_blocks.begin_mut(), new_blocks.end_mut());
    }

    #[inline]
    pub unsafe fn set_blocks(&self, blocks: Ptr<ZoneVector<Ptr<BasicBlock>>>) { self.blocks.assign_other(blocks); }

    #[inline]
    pub unsafe fn tagged_stack_slots(&self) -> u32 { self.tagged_stack_slots }

    #[inline]
    pub unsafe fn untagged_stack_slots(&self) -> u32 { self.untagged_stack_slots }

    #[inline]
    pub unsafe fn max_call_stack_args(&self) -> u32 { self.max_call_stack_args }

    #[inline]
    pub unsafe fn max_deopted_stack_size(&self) -> u32 { self.max_deopted_stack_size }

    #[inline]
    pub unsafe fn set_tagged_stack_slots(&self, stack_slots: u32) {
        rt::dcheck!(MAX_UINT32 == self.tagged_stack_slots);
        rt::dcheck!(MAX_UINT32 != stack_slots);
        self.m().tagged_stack_slots = stack_slots;
    }

    #[inline]
    pub unsafe fn set_untagged_stack_slots(&self, stack_slots: u32) {
        rt::dcheck!(MAX_UINT32 == self.untagged_stack_slots);
        rt::dcheck!(MAX_UINT32 != stack_slots);
        self.m().untagged_stack_slots = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_call_stack_args(&self, stack_slots: u32) {
        rt::dcheck!(MAX_UINT32 == self.max_call_stack_args);
        rt::dcheck!(MAX_UINT32 != stack_slots);
        self.m().max_call_stack_args = stack_slots;
    }

    #[inline]
    pub unsafe fn set_max_deopted_stack_size(&self, size: u32) {
        rt::dcheck!(MAX_UINT32 == self.max_deopted_stack_size);
        rt::dcheck!(MAX_UINT32 != size);
        self.m().max_deopted_stack_size = size;
    }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size(&self) -> i32 { self.total_inlined_bytecode_size }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size(&self, size: i32) {
        self.m().total_inlined_bytecode_size = self.total_inlined_bytecode_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_inlined_bytecode_size_small(&self) -> i32 { self.total_inlined_bytecode_size_small }

    #[inline]
    pub unsafe fn add_inlined_bytecode_size_small(&self, size: i32) {
        self.m().total_inlined_bytecode_size_small = self.total_inlined_bytecode_size_small.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_peeled_bytecode_size(&self) -> i32 { self.total_peeled_bytecode_size }

    #[inline]
    pub unsafe fn add_peeled_bytecode_size(&self, size: i32) {
        self.m().total_peeled_bytecode_size = self.total_peeled_bytecode_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn total_nodes(&self) -> i32 { self.total_nodes }

    #[inline]
    pub unsafe fn increment_total_nodes(&self) { self.m().total_nodes = self.total_nodes.wrapping_add(1); }

    #[inline]
    pub unsafe fn heap_constants(&self) -> Ptr<ZoneMap<HeapObjectRef, Ptr<HeapConstant>>> { self.heap_constants.p() }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<ZoneMap<RootIndex, Ptr<RootConstant>>> { self.root_constants.p() }

    #[inline]
    pub unsafe fn smi(&self) -> Ptr<ZoneMap<i32, Ptr<SmiConstant>>> { self.smi_constants.p() }

    #[inline]
    pub unsafe fn tagged_index(&self) -> Ptr<ZoneMap<i32, Ptr<TaggedIndexConstant>>> { self.tagged_index_constants.p() }

    #[inline]
    pub unsafe fn int32(&self) -> Ptr<ZoneMap<i32, Ptr<Int32Constant>>> { self.int32_constants.p() }

    #[inline]
    pub unsafe fn uint32(&self) -> Ptr<ZoneMap<u32, Ptr<Uint32Constant>>> { self.uint32_constants.p() }

    #[inline]
    pub unsafe fn intptr(&self) -> Ptr<ZoneMap<isize, Ptr<IntPtrConstant>>> { self.intptr_constants.p() }

    #[inline]
    pub unsafe fn float64(&self) -> Ptr<ZoneMap<usize, Ptr<Float64Constant>>> { self.float64_constants.p() }

    #[inline]
    pub unsafe fn holey_float64(&self) -> Ptr<ZoneMap<usize, Ptr<HoleyFloat64Constant>>> {
        self.holey_float64_constants.p()
    }

    #[inline]
    pub unsafe fn heap_number(&self) -> Ptr<ZoneMap<usize, Ptr<HeapConstant>>> { self.heap_number_constants.p() }

    #[inline]
    pub unsafe fn trusted_constants(&self) -> Ptr<ZoneMap<HeapObjectRef, Ptr<TrustedConstant>>> {
        self.trusted_constants.p()
    }

    #[inline]
    pub unsafe fn osr_values(&self) -> Ptr<ZoneVector<Ptr<InitialValue>>> { self.osr_values.p() }

    #[inline]
    pub unsafe fn parameters(&self) -> Ptr<ZoneVector<Ptr<ValueNode>>> { self.parameters.p() }

    #[inline]
    pub unsafe fn inlineable_calls(&self) -> Ptr<MaglevCallSiteCandidates> { self.inlineable_calls.p() }

    #[inline]
    pub unsafe fn peelable_loops(&self) -> Ptr<MaglevPeelableLoops> { self.peelable_loops.p() }

    #[inline]
    pub unsafe fn eager_deopt_top_frames(&self) -> Ptr<ZoneAbslFlatHashSetDeoptFrame> {
        self.eager_deopt_top_frames.p()
    }

    #[inline]
    pub unsafe fn add_eager_top_frame(&self, frame: Ptr<DeoptFrame>) {
        RawHashSetDeoptFrame::insert_value(&self.eager_deopt_top_frames, frame.p());
    }

    #[inline]
    pub unsafe fn lazy_deopt_top_frames(&self) -> Ptr<ZoneAbslFlatHashMapRegister> { self.lazy_deopt_top_frames.p() }

    #[inline]
    pub unsafe fn add_lazy_top_frame(
        &self,
        mut frame: Ptr<DeoptFrame>,
        result_location: bytecode_register::Register,
        result_size: i32,
    ) {
        let it = RawHashSetRegister::find_mut::<
            Ptr<DeoptFrame>,
            map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
            (),
        >(&self.lazy_deopt_top_frames, frame.p());
        if eq(
            it.p(),
            Ptr::to(&mut RawHashSetRegister::end_mut::<
                map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
            >(&self.lazy_deopt_top_frames)),
        ) {
            RawHashSetRegister::emplace::<pair<bytecode_register::Register, i32>, ()>(
                &self.lazy_deopt_top_frames,
                frame.p(),
                Ptr::to(&mut make_pair::<
                    Ptr<bytecode_register::Register>,
                    Ptr<i32>,
                    _,
                    _,
                    bytecode_register::Register,
                    i32,
                >(result_location, result_size)),
            );
        }
    }

    #[inline]
    pub unsafe fn clear_recorded_frames(&self) {
        RawHashSetDeoptFrame::clear(&self.eager_deopt_top_frames);
        RawHashSetRegister::clear(&self.lazy_deopt_top_frames);
    }

    /// If the key K of the map escape, all the set allocations_escape_map[K] must
    /// also escape.
    #[inline]
    pub unsafe fn allocations_escape_map(
        &self,
    ) -> Ptr<ZoneMap<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>> {
        self.allocations_escape_map.p()
    }

    /// The K of the map can be elided if it hasn't escaped and all the set
    /// allocations_elide_map[K] can also be elided.
    #[inline]
    pub unsafe fn allocations_elide_map(
        &self,
    ) -> Ptr<ZoneMap<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>> {
        self.allocations_elide_map.p()
    }

    #[inline]
    pub unsafe fn register_inputs(&self) -> Ptr<RegListBase<Register>> { self.register_inputs.p() }

    #[inline]
    pub unsafe fn inlined_functions(&self) -> Ptr<ZoneVector<InlinedFunctionHolder>> { self.inlined_functions.p() }

    #[inline]
    pub unsafe fn inlining_tree_debug_info(&self) -> Ptr<InliningTreeDebugInfo> { self.inlining_tree_debug_info }

    #[inline]
    pub unsafe fn set_inlining_tree_debug_info(&self, tree: Ptr<InliningTreeDebugInfo>) {
        self.m().inlining_tree_debug_info = tree;
    }

    #[inline]
    pub unsafe fn has_recursive_calls(&self) -> bool { self.has_recursive_calls }

    #[inline]
    pub unsafe fn set_has_recursive_calls(&self, value: bool) { self.m().has_recursive_calls = value; }

    #[inline]
    pub unsafe fn is_osr(&self) -> bool { self.compilation_info.toplevel_compilation_unit().is_osr() }

    #[inline]
    pub unsafe fn min_maglev_stackslots_for_unoptimized_frame_size(&self) -> u32 {
        rt::dcheck!(self.is_osr());
        if self.osr_values().size() == 0 {
            return InitialValue::stack_slot_with_register_index(0);
        }
        (*self.osr_values().back_mut()).stack_slot().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn new_object_id(&self) -> u32 {
        let v = self.object_ids;
        self.m().object_ids = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn set_has_resumable_generator(&self) { self.m().has_resumable_generator = true; }

    #[inline]
    pub unsafe fn has_resumable_generator(&self) -> bool { self.has_resumable_generator }

    #[inline]
    pub unsafe fn set_has_arguments_elements(&self) { self.m().has_arguments_elements = true; }

    #[inline]
    pub unsafe fn has_arguments_elements(&self) -> bool { self.has_arguments_elements }

    #[inline]
    pub unsafe fn set_may_have_unreachable_blocks(&self, value: bool) { self.m().may_have_unreachable_blocks = value; }

    #[inline]
    pub unsafe fn may_have_unreachable_blocks(&self) -> bool { self.may_have_unreachable_blocks }

    #[inline]
    pub unsafe fn set_may_have_truncation(&self, value: bool) { self.m().may_have_truncation = value; }

    #[inline]
    pub unsafe fn may_have_truncation(&self) -> bool { self.may_have_truncation }

    #[inline]
    // DCHECK(Smi::is_valid(constant));
    pub unsafe fn get_smi_constant(&self, constant: i32) -> Ptr<SmiConstant> {
        self.get_or_add_new_constant_node::<_, _, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }, NodeBase>(
            self.smi_constants.p(),
            constant,
        )
    }

    #[inline]
    // DCHECK(TaggedIndex::is_valid(constant));
    pub unsafe fn get_tagged_index_constant(&self, constant: i32) -> Ptr<TaggedIndexConstant> {
        self.get_or_add_new_constant_node::<_, _, { NodeBase::OPCODE_OF_TAGGED_INDEX_CONSTANT as u16 }, NodeBase>(
            self.tagged_index_constants.p(),
            constant,
        )
    }

    #[inline]
    pub unsafe fn get_int32_constant(&self, constant: i32) -> Ptr<Int32Constant> {
        self.get_or_add_new_constant_node::<_, _, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }, Int32Constant>(
            self.int32_constants.p(),
            constant,
        )
    }

    #[inline]
    pub unsafe fn get_int_ptr_constant(&self, constant: isize) -> Ptr<IntPtrConstant> {
        self.get_or_add_new_constant_node(self.intptr_constants.p(), constant)
    }

    #[inline]
    pub unsafe fn get_uint32_constant(&self, constant: u32) -> Ptr<Uint32Constant> {
        self.get_or_add_new_constant_node(self.uint32_constants.p(), constant)
    }

    #[inline]
    pub unsafe fn get_float64_constant(&self, constant: f64) -> Ptr<Float64Constant> {
        self.get_float64_constant_float64(Float64::from_bits(double_to_uint64(constant)))
    }

    #[inline]
    pub unsafe fn get_float64_constant_float64(&self, constant: Float64) -> Ptr<Float64Constant> {
        self.get_or_add_new_constant_node::<_, _, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }, _>(
            self.float64_constants.p(),
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn get_holey_float64_constant(&self, constant: Float64) -> Ptr<HoleyFloat64Constant> {
        self.get_or_add_new_constant_node::<_, _, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_CONSTANT as u16 }, _>(
            self.holey_float64_constants.p(),
            constant.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn get_root_constant(&self, index: RootIndex) -> Ptr<RootConstant> {
        self.get_or_add_new_constant_node(self.root_constants.p(), index)
    }

    #[inline]
    pub unsafe fn get_boolean_constant(&self, value: bool) -> Ptr<RootConstant> {
        self.get_root_constant(if value { RootIndex::TrueValue } else { RootIndex::FalseValue })
    }

    #[inline]
    pub unsafe fn get_dead_value(&self) -> Ptr<DeadValue> {
        let dead_value = NodeBase::make_usize_dead_value(self.zone(), 0);
        if self.has_graph_labeller() {
            self.graph_labeller().register_node(dead_value.base.base.base.base.base.base.p());
        }
        dead_value
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.compilation_info.zone() }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.compilation_info.broker() }

    #[inline]
    pub unsafe fn max_block_id(&self) -> u32 { self.max_block_id }

    #[inline]
    pub unsafe fn is_tracing_enabled(&self) -> bool { self.compilation_info.is_tracing_enabled() }

    #[inline]
    pub unsafe fn has_graph_labeller(&self) -> bool { self.compilation_info.has_graph_labeller() }

    #[inline]
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.compilation_info.graph_labeller() }

    #[inline]
    pub unsafe fn compilation_info(&self) -> Ptr<MaglevCompilationInfo> { self.compilation_info }

    #[inline]
    pub unsafe fn kna_pool(&self) -> Ptr<KNAPool> { self.kna_pool.p() }

    #[inline]
    pub unsafe fn create_new_constant_node<NodeT: Copy, T: Copy, const N: u16, U: Copy>(
        &self,
        args: i32,
        args_2: Ptr<T>,
    ) -> Ptr<NodeT>
    where
        NodeBase: Make<T, NodeT, Ptr<T>, N, 0, U>,
    {
        let node = <NodeBase as Make<T, NodeT, Ptr<T>, N, 0, U>>::make(self.zone(), args as usize, args_2);
        if self.has_graph_labeller() {
            self.graph_labeller().register_node(node.cast());
        }
        if V8_FLAGS.trace_maglev_graph_building.to_value() && self.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(self.compilation_info())));
            t.shl_trace_new_node(Ptr::to(&mut TraceNewNode { node: node.cast() }));
        }
        node
    }

    #[inline]
    pub unsafe fn get_or_add_new_constant_node<NodeT: Copy, T: Copy, const N: u16, U: Copy>(
        &self,
        container: Ptr<ZoneMap<T, Ptr<NodeT>>>,
        mut constant: T,
    ) -> Ptr<NodeT>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, Ptr<NodeT>>, pair<T, Ptr<NodeT>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, Ptr<NodeT>>, pair<T, Ptr<NodeT>>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<T, Ptr<NodeT>>,
            __map_value_compare<T, pair<T, Ptr<NodeT>>, less<T>>,
            ZoneAllocator<pair<T, Ptr<NodeT>>>,
            ZoneAllocator<__tree_node<__value_type<T, Ptr<NodeT>>, pair<T, Ptr<NodeT>>>>,
        >: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, Ptr<NodeT>>>,
        NodeBase: Make<T, NodeT, Ptr<T>, N, 0, U>,
        pair<T, Ptr<NodeT>>: New<T, Ptr<NodeT>, Ptr<T>, Ptr<Ptr<NodeT>>>,
    {
        let it = container.find_mut(constant.p());
        if map::eq(it, container.end_mut()) {
            let mut node = self.create_new_constant_node::<NodeT, _, N, U>(0, constant.p());
            container.emplace_ref(constant.p(), node.p());
            return node;
        }
        it.arrow().second
    }

    #[inline]
    pub unsafe fn create_new_constant_node_trusted_constant(
        &self,
        args: i32,
        args_2: Ptr<HeapObjectRef>,
        args_3: Ptr<TrustedPointerTag>,
    ) -> Ptr<TrustedConstant> {
        let node = NodeBase::make_usize_with_2_args::<
            TrustedConstant,
            Ptr<HeapObjectRef>,
            Ptr<TrustedPointerTag>,
            _,
            _,
            0,
            0,
        >(self.zone(), args as usize, args_2, args_3);
        if self.has_graph_labeller() {
            self.graph_labeller().register_node(node.cast());
        }
        if V8_FLAGS.trace_maglev_graph_building.to_value() && self.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(self.compilation_info())));
            t.shl_trace_new_node(Ptr::to(&mut TraceNewNode { node: node.cast() }));
        }
        node
    }
}

pub trait Make<T, Derived, Args0, const N: u16, const M: usize, U>: Sized {
    unsafe fn make(zone: Ptr<Zone>, input_count: usize, args: Ptr<T>) -> Ptr<Derived>;
}

impl Graph {
    /// Replace conversions in frame states by what they convert.
    pub unsafe fn unwrap_deopt_frames(&self) {
        let begin = RawHashSetDeoptFrame::begin_mut::<Ptr<DeoptFrame>>(&self.eager_deopt_top_frames);
        let end = RawHashSetDeoptFrame::end_mut::<Ptr<DeoptFrame>>(&self.eager_deopt_top_frames);
        while ne(begin.p(), end.p()) {
            {
                let top_frame = *begin.deref();
                rt::local!(t = EagerDeoptInfo::construct(self.zone(), top_frame, FeedbackSource::new()));
                t.unwrap();
            }
            begin.inc();
        }
        let begin_2 = RawHashSetRegister::begin_mut::<
            map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
        >(&self.lazy_deopt_top_frames);
        let end_2 = RawHashSetRegister::end_mut::<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>(
            &self.lazy_deopt_top_frames,
        );
        while ne(begin_2.p(), end_2.p()) {
            {
                let pair { first: top_frame, second: result_location } = *begin_2.deref();
                rt::local!(
                    t_2 = LazyDeoptInfo::construct(
                        self.zone(),
                        top_frame,
                        result_location.first,
                        result_location.second,
                        FeedbackSource::new()
                    )
                );
                t_2.unwrap();
            }
            begin_2.inc();
        }
    }

    pub unsafe fn unwrap_virtual_objects(&self) {
        rt::object!(visited = ZoneAbslFlatHashSetVirtualObject::construct(self.zone(), 0));
        let unwrap_objects = move |top_frame: Ptr<DeoptFrame>| {
            let range = top_frame.get_virtual_objects();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let object = *begin.deref();
                // Frames can share the end of their lists.
                if !RawHashSetVirtualObject::insert_value(&*visited, object.p()).second {
                    return;
                }
                object.unwrap_conversions_for_deopt();
                begin.inc();
            }
        };
        let begin = RawHashSetDeoptFrame::begin_mut::<Ptr<DeoptFrame>>(&self.eager_deopt_top_frames);
        let end = RawHashSetDeoptFrame::end_mut::<Ptr<DeoptFrame>>(&self.eager_deopt_top_frames);
        while ne(begin.p(), end.p()) {
            let top_frame = *begin.deref();
            unwrap_objects(top_frame);
            begin.inc();
        }
        let begin_2 = RawHashSetRegister::begin_mut::<
            map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>,
        >(&self.lazy_deopt_top_frames);
        let end_2 = RawHashSetRegister::end_mut::<map_slot_type<Ptr<DeoptFrame>, pair<bytecode_register::Register, i32>>>(
            &self.lazy_deopt_top_frames,
        );
        while ne(begin_2.p(), end_2.p()) {
            let parts = begin_2.deref();
            let top_frame = parts.first.p();
            unwrap_objects(*top_frame);
            begin_2.inc();
        }
    }

    pub unsafe fn get_heap_number_constant(&self, constant: f64) -> Ptr<HeapConstant> {
        let mut bits = Float64::with_value(constant).get_bits();
        let it = self.heap_number_constants.find_mut(bits.p());
        if map::eq(it, self.heap_number_constants.end_mut()) {
            let number = self
                .broker()
                .local_isolate()
                .factory()
                .new_heap_number_from_bits::<{ AllocationType::Old as u8 }, LocalIsolate>(bits);
            let mut number_ref = make_ref_handle::<_, HeapNumberRef>(
                self.broker(),
                self.broker().canonical_persistent_handle_handle::<_, Tagged<HeapNumber>>(number),
            );
            let mut node = self.create_new_constant_node::<HeapConstant, _, _, _>(0, number_ref.p());
            self.heap_number_constants.emplace_ref(bits.p(), node.p());
            return node;
        }
        it.arrow().second
    }

    pub unsafe fn iterate_graph_and_sweep_dead_blocks(&self, is_dead: impl Fn(Ptr<BasicBlock>) -> bool + Copy) {
        let mut current = self.blocks.begin_mut();
        let mut last_non_dead = current;
        while current != self.blocks.end_mut() {
            if is_dead(*current) {
                (*current).mark_dead();
            } else {
                if current != last_non_dead {
                    // Move current to last non dead position.
                    *last_non_dead.m() = *current;
                }
                last_non_dead = last_non_dead.add(1);
            }
            current = current.add(1);
        }
        if current != last_non_dead {
            self.blocks.resize_usize(self.blocks.size().wrapping_sub(rt::ptr_diff(current, last_non_dead) as usize));
        }
    }

    /// Resolve the scope info of a context value.
    /// An empty result means we don't statically know the context's scope.
    pub unsafe fn context_may_alias(&self, context: Ptr<ValueNode>, scope_info: OptionalScopeInfoRef) -> bool {
        // TODO(verwaest): Do something better.
        true
    }

    pub unsafe fn remove_unreachable_blocks(&self) {
        rt::dcheck!(self.may_have_unreachable_blocks());
        rt::object!(
            reachable_blocks = VectorBool::construct_with_bool(self.max_block_id() as usize, Ptr::to(&mut false))
        );
        rt::scoped!(
            vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>,
            worklist = vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::new()
        );
        // DCHECK(!blocks().empty());
        let initial_bb = *self.blocks().front_mut();
        worklist.push_back_copy(initial_bb);
        Ptr::to(&mut reachable_blocks.index_mut(initial_bb.id() as usize)).assign(true);
        rt::dcheck!(!initial_bb.is_loop());
        while !worklist.empty() {
            let current = *worklist.back_mut();
            worklist.pop_back();
            if current.is_dead() {
                continue;
            }
            current.for_each_node_and_control({
                let worklist = worklist.p();
                move |node: Ptr<NodeBase>| {
                    let catch_block = node.get_live_catch_block();
                    if catch_block.is_null() {
                        return;
                    }
                    if catch_block.is_dead() {
                        return;
                    }
                    if !reachable_blocks.index_mut(catch_block.id() as usize).to_bool() {
                        Ptr::to(&mut reachable_blocks.index_mut(catch_block.id() as usize)).assign(true);
                        worklist.push_back_copy(catch_block);
                    }
                }
            });
            current.for_each_successor({
                let worklist = worklist.p();
                move |succ: Ptr<BasicBlock>| {
                    if !reachable_blocks.index_mut(succ.id() as usize).to_bool() {
                        Ptr::to(&mut reachable_blocks.index_mut(succ.id() as usize)).assign(true);
                        worklist.push_back_copy(succ);
                    }
                }
            });
        }
        // Sweep dead blocks and remove unreachable predecessors.
        self.iterate_graph_and_sweep_dead_blocks(move |bb: Ptr<BasicBlock>| -> bool {
            if !reachable_blocks.index_mut(bb.id() as usize).to_bool() {
                return true;
            }
            rt::dcheck!(!bb.is_dead());
            // If block doesn't have a merge state, it has only one predecessor, so
            // it must be the reachable one.
            if !bb.has_state() {
                return false;
            }
            if bb.is_loop() && !reachable_blocks.index_mut(bb.backedge_predecessor().id() as usize).to_bool() {
                // If the backedge predecessor is not reachable, we can turn the loop
                // into a regular block.
                bb.state().turn_loop_into_regular_block();
            }
            let mut i = bb.predecessor_count().wrapping_sub(1);
            while i >= 0 {
                if !reachable_blocks.index_mut(bb.predecessor_at(i).id() as usize).to_bool() {
                    bb.state().remove_predecessor_at(i);
                }
                i -= 1;
            }
            false
        });
        self.set_may_have_unreachable_blocks(false);
    }

    pub unsafe fn get_constant(&self, ref_: ObjectRef) -> Ptr<ValueNode> {
        if ref_.is_smi() {
            return self.get_smi_constant(ref_.as_smi()).base.base.base.base.p();
        }
        let mut constant = ref_.as_heap_object();
        let mut root_index = self.broker().find_root_index(constant);
        if root_index.has_value() {
            return self.get_root_constant(*root_index.deref_mut()).cast();
        }
        if constant.is_string() {
            constant = Ptr::to(&mut constant.as_string()).unpack_if_thin(self.broker()).base.base;
            root_index = self.broker().find_root_index(constant);
            if root_index.has_value() {
                return self.get_root_constant(*root_index.deref_mut()).cast();
            }
        }
        self.get_or_add_new_constant_node(self.heap_constants.p(), ref_.as_heap_object()).cast()
    }

    pub unsafe fn get_trusted_constant(&self, mut ref_: HeapObjectRef, mut tag: TrustedPointerTag) -> Ptr<ValueNode> {
        let it = self.trusted_constants.find_mut(ref_.p());
        if map::eq(it, self.trusted_constants.end_mut()) {
            let mut node = self.create_new_constant_node_trusted_constant(0, ref_.p(), tag.p());
            self.trusted_constants.emplace_ref(ref_.p(), node.p());
            return node.base.base.base.base.p();
        }
        sbxcheck_eq!(it.arrow().second.tag(), tag, c"it->second->tag() == tag");
        it.arrow().second.base.base.base.base.p()
    }
}
