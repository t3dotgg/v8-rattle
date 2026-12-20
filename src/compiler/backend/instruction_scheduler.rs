// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-scheduler.cc, src/compiler/backend/instruction-scheduler.h

use crate::lib::algorithm::{copy_if, find_ptr, for_each, max_element_with_comp, partition};
use crate::lib::array::{ArrayArchInstResource, array};
use crate::lib::iterator::{
    BackInsertIteratorScheduleGraphNode, WrapIterArchInstResource, back_inserter, eq_wrap_iter, ne_ptr,
    reverse_iterator,
};
use crate::lib::optional::optional;
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{UnorderedMapScheduleGraphNode, eq};
use crate::lib::utility::pair;
use crate::src::base::container_utils;
use crate::src::base::bit_field::BitFieldArchOpcode;
use crate::src::base::iterator::reversed;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_array_gen;
use crate::src::compiler::backend::instruction::{
    ConstantOperand, Instruction, InstructionOperand, InstructionSequence, RpoNumber, UnallocatedOperand,
    print_arch_opcode,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, MemoryAccessMode};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::copies::lib::iterator::advance_schedule_graph_node;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneUnorderedMapScheduleGraphNode, ZoneVector};
use rt::offset_of;

/// A set of flags describing properties of the instructions so that the
/// scheduler is aware of dependencies between instructions.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchOpcodeFlags {
    NoOpcodeFlags = 0,
    /// The instruction has some side effects (memory
    /// store, function call...)
    HasSideEffect = 1,
    /// The instruction is a memory load.
    IsLoadOperation = 2,
    /// The instruction may be associated with a
    /// deopt or trap check which must be run before
    /// instruction e.g. div on Intel platform which
    /// will raise an exception when the divisor is
    /// zero.
    MayNeedDeoptOrTrapCheck = 4,
    /// The instruction can cause GC or it reads/writes registers
    /// that are not explicitly given. Nothing can be reordered
    /// across such an instruction.
    IsBarrier = 8,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchInstResource {
    Fetch,
    IntSingle,
    IntMulti,
    FP,
    Load,
    Store,
    NumResources,
}

impl ArchInstResource {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn arch_inst_resource(number: u8) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceAllocation {
    pub total_units: array<i8, 6>,
    pub free_units: array<i8, 6>,
}

impl ResourceAllocation {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut resources: ArrayArchInstResource) {
        (*this).total_units = array::<i8, 6> { __elems: [0; 6] };
        (*this).free_units = array::<i8, 6> { __elems: [0; 6] };
        let mut begin = ArrayArchInstResource::begin(&raw mut resources);
        let end = ArrayArchInstResource::end(&raw mut resources);
        while !eq_wrap_iter::<pair<ArchInstResource, i8>>(begin, end) {
            let pair { first: resource, second: units } = *begin.deref();
            Self::set_units(this, resource, units);
            WrapIterArchInstResource::inc_2(&raw mut begin);
        }
        Self::reset(this);
    }

    #[inline]
    pub unsafe fn mark_issue(this: *mut Self, resource: ArchInstResource) {
        let index = resource as i32;
        let p = array::<i8, 6>::index(&raw mut (*this).free_units, index as usize);
        *p = (*p).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn can_issue(this: *const Self, resource: ArchInstResource) -> bool {
        Self::get_free_units(this, resource) != 0
    }

    /// Get the number of free units of the given resource.
    #[inline]
    pub unsafe fn get_free_units(this: *const Self, resource: ArchInstResource) -> i8 {
        *array::<i8, 6>::index_const(&raw const (*this).free_units, resource as usize)
    }

    /// Reset the allocation table.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        for i in 0..ArchInstResource::NumResources as i32 {
            Self::free_units(this, ArchInstResource::arch_inst_resource(i as u8));
        }
    }

    /// Set the maximum number of units for the given resource.
    #[inline]
    pub unsafe fn set_units(this: *mut Self, resource: ArchInstResource, units: i8) {
        *array::<i8, 6>::index(&raw mut (*this).total_units, resource as usize) = units;
    }

    /// Set the number of free units to the maximum available.
    #[inline]
    pub unsafe fn free_units(this: *mut Self, resource: ArchInstResource) {
        let total = Self::get_total_units(this, resource);
        *array::<i8, 6>::index(&raw mut (*this).free_units, resource as usize) = total;
    }

    /// Get the total number of units of the given resource.
    #[inline]
    pub unsafe fn get_total_units(this: *const Self, resource: ArchInstResource) -> i8 {
        *array::<i8, 6>::index_const(&raw const (*this).total_units, resource as usize)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SchedulingDirection {
    Forward,
    Backward,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UseTieBreaker {
    Disable,
    Enable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler {
    pub zone: *mut Zone,
    pub sequence: *mut InstructionSequence,
    pub forward_sequence: SmallZoneVector<*mut Instruction, 8>,
    pub backward_sequence: SmallZoneVector<*mut Instruction, 8>,
    pub graph: ZoneVector<*mut ScheduleGraphNode>,
    pub forward_ready_list: SchedulingQueue<{ SchedulingDirection::Forward as u8 }>,
    pub backward_ready_list: SchedulingQueue<{ SchedulingDirection::Backward as u8 }>,
    /// Last side effect instruction encountered while building the graph.
    pub last_side_effect_instr: *mut ScheduleGraphNode,
    /// Set of load instructions encountered since the last side effect instruction
    /// which will be added as predecessors of the next instruction with side
    /// effects.
    pub pending_loads: ZoneVector<*mut ScheduleGraphNode>,
    /// Last deoptimization or trap instruction encountered while building the
    /// graph.
    pub last_deopt_or_trap: *mut ScheduleGraphNode,
    /// Keep track of definition points for virtual registers. This is used to
    /// record operand dependencies in the scheduling graph.
    pub operands_map: ZoneUnorderedMapScheduleGraphNode,
}

impl InstructionScheduler {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapScheduleGraphNode::destroy(&raw mut (*this).operands_map);
    }
}

/// A scheduling graph node.
/// Represent an instruction and their dependencies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleGraphNode {
    pub instr: *mut Instruction,
    pub successors: SmallZoneVector<*mut ScheduleGraphNode, 8>,
    pub data_successors: SmallZoneVector<*mut ScheduleGraphNode, 8>,
    pub predecessors: SmallZoneVector<*mut ScheduleGraphNode, 8>,
    pub data_predecessors: SmallZoneVector<*mut ScheduleGraphNode, 8>,
    /// Number of unscheduled predecessors for this node.
    pub unscheduled_predecessors_count: i32,
    /// Number of unscheduled successors for this node.
    pub unscheduled_successor_count: i32,
    /// Estimate of the instruction latency (the number of cycles it takes for
    /// instruction to complete).
    pub latency: i32,
    /// The sum of all the latencies on the path from this node to the end of
    /// the graph (i.e. a node with no successor).
    pub total_forward_latency: i32,
    /// The sum of all the latencies on the path from this node to the start of
    /// the graph (i.e. a node with no predecessor).
    pub total_backward_latency: i32,
    /// The scheduler keeps a nominal cycle count to keep track of when the
    /// result of an instruction is available. This field is updated by the
    /// scheduler to indicate when the value of all the operands of this
    /// instruction will be available.
    pub start_cycle: i32,
    /// The hardware resource that instr requires.
    pub resource: ArchInstResource,
}

impl ScheduleGraphNode {
    /// Check if all the predecessors of this instruction have been scheduled.
    #[inline]
    pub unsafe fn has_unscheduled_predecessor(this: *mut Self) -> bool { (*this).unscheduled_predecessors_count != 0 }

    /// Check if all the successors of this instruction have been scheduled.
    #[inline]
    pub unsafe fn has_unscheduled_successor(this: *mut Self) -> bool { (*this).unscheduled_successor_count != 0 }

    /// Record that we have scheduled one of the predecessors of this node.
    #[inline]
    pub unsafe fn drop_unscheduled_predecessor(this: *mut Self) {
        (*this).unscheduled_predecessors_count = (*this).unscheduled_predecessors_count.wrapping_sub(1);
    }

    /// Record that we have scheduled one of the successors of this node.
    #[inline]
    pub unsafe fn drop_unscheduled_successor(this: *mut Self) {
        (*this).unscheduled_successor_count = (*this).unscheduled_successor_count.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn unscheduled_predecessors_count(this: *const Self) -> i32 { (*this).unscheduled_predecessors_count }

    #[inline]
    pub unsafe fn unscheduled_successor_count(this: *const Self) -> i32 { (*this).unscheduled_successor_count }

    #[inline]
    pub unsafe fn instruction(this: *mut Self) -> *mut Instruction { (*this).instr }

    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut SmallZoneVector<*mut Self, 8> { &raw mut (*this).successors }

    #[inline]
    pub unsafe fn data_successors(this: *const Self) -> *const SmallZoneVector<*mut Self, 8> {
        &raw const (*this).data_successors
    }

    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut SmallZoneVector<*mut Self, 8> { &raw mut (*this).predecessors }

    #[inline]
    pub unsafe fn data_predecessors(this: *const Self) -> *const SmallZoneVector<*mut Self, 8> {
        &raw const (*this).data_predecessors
    }

    #[inline]
    pub unsafe fn latency(this: *const Self) -> i32 { (*this).latency }

    #[inline]
    pub unsafe fn total_forward_latency(this: *const Self) -> i32 { (*this).total_forward_latency }

    #[inline]
    pub unsafe fn set_total_forward_latency(this: *mut Self, latency: i32) { (*this).total_forward_latency = latency; }

    #[inline]
    pub unsafe fn total_backward_latency(this: *const Self) -> i32 { (*this).total_backward_latency }

    #[inline]
    pub unsafe fn set_total_backward_latency(this: *mut Self, latency: i32) {
        (*this).total_backward_latency = latency;
    }

    #[inline]
    pub unsafe fn start_cycle(this: *const Self) -> i32 { (*this).start_cycle }

    #[inline]
    pub unsafe fn set_start_cycle(this: *mut Self, start_cycle: i32) { (*this).start_cycle = start_cycle; }

    #[inline]
    pub unsafe fn resource(this: *const Self) -> ArchInstResource { (*this).resource }
}

/// Keep track of all nodes ready to be scheduled (i.e. all their dependencies
/// have been scheduled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulingQueue<const DIRECTION: u8> {
    pub ready: SmallZoneVector<*mut ScheduleGraphNode, 8>,
    pub waiting: SmallZoneVector<*mut ScheduleGraphNode, 16>,
    pub resource_table: ResourceAllocation,
    pub random_number_generator: optional<RandomNumberGenerator>,
}

impl<const DIRECTION: u8> SchedulingQueue<DIRECTION> {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { Self::is_waiting_empty(this) && Self::is_ready_empty(this) }

    #[inline]
    pub unsafe fn is_ready_empty(this: *const Self) -> bool {
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::empty(&raw const (*this).ready.base)
    }

    #[inline]
    pub unsafe fn is_waiting_empty(this: *const Self) -> bool {
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::empty(&raw const (*this).waiting.base)
    }

    #[inline]
    pub unsafe fn can_issue(this: *mut Self, resource: ArchInstResource) -> bool {
        ResourceAllocation::can_issue(Self::resource_table(this), resource)
    }

    #[inline]
    pub unsafe fn can_issue_schedule_graph_node(this: *mut Self, node: *const ScheduleGraphNode) -> bool {
        ResourceAllocation::can_issue(Self::resource_table(this), ScheduleGraphNode::resource(node))
    }

    #[inline]
    pub unsafe fn mark_issue(this: *mut Self, resource: ArchInstResource) {
        ResourceAllocation::mark_issue(Self::resource_table(this), resource);
        ResourceAllocation::mark_issue(Self::resource_table(this), ArchInstResource::Fetch);
    }

    #[inline]
    pub unsafe fn resource_table(this: *mut Self) -> *mut ResourceAllocation { &raw mut (*this).resource_table }

    pub unsafe fn construct(this: *mut Self, resource_table: ResourceAllocation, zone: *mut Zone) {
        SmallZoneVector::<*mut ScheduleGraphNode, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).ready, zone);
        SmallZoneVector::<*mut ScheduleGraphNode, 16>::construct::<{ INLINE_SIZE_16 }>(&raw mut (*this).waiting, zone);
        (*this).resource_table = resource_table;
        (*this).random_number_generator = {
            let mut t = rt::room!(RandomNumberGenerator);
            RandomNumberGenerator::construct_with_seed(&raw mut t, (*V8_FLAGS.p()).random_seed.to_i32() as isize);
            optional::<RandomNumberGenerator>::from_v_5(&raw mut t)
        };
    }

    pub unsafe fn add_node(this: *mut Self, node: *mut ScheduleGraphNode) {
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::push_back(&raw mut (*this).waiting.base, node);
    }

    pub unsafe fn add_ready(this: *mut Self, node: *mut ScheduleGraphNode) {
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::push_back(&raw mut (*this).ready.base, node);
    }

    pub unsafe fn advance(this: *mut Self, cycle: i32) {
        trace!(c"Advancing Cycle\n".as_ptr());
        let is_ready = AdvanceClosure::<DIRECTION> { cycle };
        let it = partition::<*mut *mut ScheduleGraphNode, AdvanceClosure<DIRECTION>>(
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::begin(&raw mut (*this).waiting.base),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::end(&raw mut (*this).waiting.base),
            is_ready,
        );
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::insert_pos::<*mut *mut ScheduleGraphNode>(
            &raw mut (*this).ready.base,
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(&raw mut (*this).ready.base),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::begin(&raw mut (*this).waiting.base),
            it,
        );
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::erase_with_erase_end(
            &raw mut (*this).waiting.base,
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 16>::begin(&raw mut (*this).waiting.base),
            it,
        );
        ResourceAllocation::reset(Self::resource_table(this));
    }

    pub unsafe fn pop_best_candidate<const USE_TIE_BREAKER: u8>(this: *mut Self, cycle: i32) -> *mut ScheduleGraphNode
    where
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, USE_TIE_BREAKER>: Call,
    {
        if SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::empty(&raw const (*this).ready.base) {
            trace!(c"Ready queue empty\n".as_ptr());
            return std::ptr::null_mut::<ScheduleGraphNode>();
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            {
                if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
                    print_f(c"Ready instructions:\n".as_ptr(), rt::va!());
                }
            }
            for candidate in rt::each(
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(&raw mut (*this).ready.base),
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(&raw mut (*this).ready.base),
            ) {
                if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
                    rt::object!(ss = basic_stringstream::construct());
                    print_arch_opcode(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &BitFieldArchOpcode::decode_arch_opcode(Instruction::opcode(ScheduleGraphNode::instruction(
                            *candidate,
                        ))),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"- %s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str({
                                basic_stringstream::str(t.p(), ss);
                                t.live()
                            })),
                        );
                    }
                }
            }
            ResourceAllocation::print_state(Self::resource_table(this));
        }
        if !Self::can_issue(this, ArchInstResource::Fetch) {
            trace!(c"Can't fetch anymore\n".as_ptr());
            return std::ptr::null_mut::<ScheduleGraphNode>();
        }
        // Filter the ready queue to only look at instructions for which we can issue.
        rt::object!(
            SmallVector<*mut ScheduleGraphNode, 8>,
            issuable = <SmallVector<*mut ScheduleGraphNode, 8>>::construct_3()
        );
        copy_if::<
            *mut *mut ScheduleGraphNode,
            BackInsertIteratorScheduleGraphNode,
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<DIRECTION, USE_TIE_BREAKER>,
        >(
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(&raw mut (*this).ready.base),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(&raw mut (*this).ready.base),
            back_inserter::<SmallVector<*mut ScheduleGraphNode, 8>>(issuable),
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2::<DIRECTION, USE_TIE_BREAKER> { this_: this },
        );
        if <SmallVector<*mut ScheduleGraphNode, 8>>::empty(issuable) {
            trace!(c"None of ready queue can issue.\n".as_ptr());
            return std::ptr::null_mut::<ScheduleGraphNode>();
        }
        if (*V8_FLAGS.p()).turbo_stress_instruction_scheduling.to_bool() {
            // Pop a random node from the queue to perform stress tests on the
            // scheduler.
            let mut candidate = <SmallVector<*mut ScheduleGraphNode, 8>>::begin(issuable);
            advance_schedule_graph_node(
                &raw mut candidate,
                RandomNumberGenerator::next_int_with_max(
                    optional::<RandomNumberGenerator>::arrow_mut(&raw mut (*this).random_number_generator),
                    <SmallVector<*mut ScheduleGraphNode, 8>>::size(issuable) as i32,
                ),
            );
            let result = *candidate;
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::erase(
                &raw mut (*this).ready.base,
                find_ptr::<*mut *mut ScheduleGraphNode, *const *mut ScheduleGraphNode, *mut ScheduleGraphNode>(
                    SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(&raw mut (*this).ready.base),
                    SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(&raw mut (*this).ready.base),
                    &raw const result,
                ),
            );
            Self::mark_issue(this, ScheduleGraphNode::resource(result));
            return result;
        }
        // Prioritize the instruction with the highest latency on the path to reach
        // the end of the graph.
        let best_candidate = max_element_with_comp::<
            *mut *mut ScheduleGraphNode,
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, USE_TIE_BREAKER>,
        >(
            <SmallVector<*mut ScheduleGraphNode, 8>>::begin(issuable),
            <SmallVector<*mut ScheduleGraphNode, 8>>::end(issuable),
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure::<DIRECTION, USE_TIE_BREAKER> { this_: this },
        );
        let result = *best_candidate;
        {
            if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
                print_f(c"Selected:\n".as_ptr(), rt::va!());
            }
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            rt::object!(ss = basic_stringstream::construct());
            print_arch_opcode(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                &BitFieldArchOpcode::decode_arch_opcode(Instruction::opcode(ScheduleGraphNode::instruction(result))),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"- %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str({
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    })),
                );
            }
        }
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::erase(
            &raw mut (*this).ready.base,
            find_ptr::<*mut *mut ScheduleGraphNode, *const *mut ScheduleGraphNode, *mut ScheduleGraphNode>(
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(&raw mut (*this).ready.base),
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(&raw mut (*this).ready.base),
                &raw const result,
            ),
        );
        Self::mark_issue(this, ScheduleGraphNode::resource(result));
        result
    }
}

impl SchedulingQueue<{ SchedulingDirection::Backward as u8 }> {
    #[inline]
    pub unsafe fn get_total_latency(this: *const Self, node: *const ScheduleGraphNode) -> i32 {
        ScheduleGraphNode::total_backward_latency(node)
    }

    /// Use this heuristic when total latencies are the same.
    #[inline]
    pub unsafe fn get_tie_break_latency(this: *const Self, node: *const ScheduleGraphNode) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = ScheduleGraphNode::latency(node);
        // Accumulate the total latency of all the predecessors that are just
        // waiting for node to be scheduled.
        let range = ScheduleGraphNode::data_predecessors(node);
        for predecessor in rt::values(
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin_const(
                range as *const SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
            ),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end_const(
                range as *const SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
            ),
        ) {
            if ScheduleGraphNode::unscheduled_successor_count(predecessor) == 1 {
                latency = latency.wrapping_add(ScheduleGraphNode::total_backward_latency(predecessor));
            }
        }
        latency as usize
    }
}

impl SchedulingQueue<{ SchedulingDirection::Forward as u8 }> {
    #[inline]
    pub unsafe fn get_total_latency(this: *const Self, node: *const ScheduleGraphNode) -> i32 {
        ScheduleGraphNode::total_forward_latency(node)
    }

    #[inline]
    pub unsafe fn get_tie_break_latency(this: *const Self, node: *const ScheduleGraphNode) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = ScheduleGraphNode::latency(node);
        // Accumulate the total latency of all the successors that are just
        // waiting for node to be scheduled.
        let range = ScheduleGraphNode::data_successors(node);
        for successor in rt::values(
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin_const(
                range as *const SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
            ),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end_const(
                range as *const SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
            ),
        ) {
            if ScheduleGraphNode::unscheduled_predecessors_count(successor) == 1 {
                latency = latency.wrapping_add(ScheduleGraphNode::total_forward_latency(successor));
            }
        }
        latency as usize
    }
}

impl InstructionScheduler {
    #[inline]
    pub unsafe fn is_barrier(this: *const Self, flags: i32) -> bool { (flags & ArchOpcodeFlags::IsBarrier as i32) != 0 }

    /// Check whether the given instruction has side effects (e.g. function call,
    /// memory store).
    #[inline]
    pub unsafe fn has_side_effect(this: *const Self, flags: i32) -> bool {
        (flags & ArchOpcodeFlags::HasSideEffect as i32) != 0
    }

    /// Return true if the instruction is a memory load.
    #[inline]
    pub unsafe fn is_load_operation(this: *const Self, flags: i32) -> bool {
        (flags & ArchOpcodeFlags::IsLoadOperation as i32) != 0
    }

    #[inline]
    pub unsafe fn can_trap(this: *const Self, instr: *const Instruction) -> bool {
        Instruction::is_trap(instr)
            || Instruction::is_conditional_trap(instr)
            || (Instruction::has_memory_access_mode(instr)
                && !matches!(Instruction::memory_access_mode(instr), MemoryAccessMode::MemoryAccessDirect))
    }

    /// The scheduler will not move the following instructions before the last
    /// deopt/trap check:
    ///  * loads (this is conservative)
    ///  * instructions with side effect
    ///  * other deopts/traps
    /// Any other instruction can be moved, apart from those that raise exceptions
    /// on specific inputs - these are filtered out by the deopt/trap check.
    #[inline]
    pub unsafe fn may_need_deopt_or_trap_check(this: *const Self, instr: *const Instruction) -> bool {
        (Self::get_instruction_flags(this, instr) & ArchOpcodeFlags::MayNeedDeoptOrTrapCheck as i32) != 0
    }

    /// Return true if the instruction cannot be moved before the last deopt or
    /// trap point we encountered.
    #[inline]
    pub unsafe fn depends_on_deopt_or_trap(this: *const Self, instr: *const Instruction, flags: i32) -> bool {
        Self::may_need_deopt_or_trap_check(this, instr)
            || Instruction::is_deoptimize_call(instr)
            || Self::can_trap(this, instr)
            || Self::has_side_effect(this, flags)
            || Self::is_load_operation(this, flags)
    }

    /// Live-in register markers are nop instructions which are emitted at the
    /// beginning of a basic block so that the register allocator will find a
    /// defining instruction for live-in values. They must not be moved.
    /// Identify nops used as a definition point for live-in registers at
    /// function entry.
    #[inline]
    pub unsafe fn is_fixed_register_parameter(this: *const Self, instr: *const Instruction) -> bool {
        matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchNop)
            && Instruction::output_count(instr) == 1
            && (*Instruction::output_at(instr, 0)).is_unallocated()
            && ((*UnallocatedOperand::cast_2(Instruction::output_at(instr, 0))).has_fixed_register_policy()
                || (*UnallocatedOperand::cast_2(Instruction::output_at(instr, 0))).has_fixed_fp_register_policy())
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn sequence(this: *mut Self) -> *mut InstructionSequence { (*this).sequence }

    #[inline]
    pub unsafe fn forward_sequence(this: *mut Self) -> *mut SmallZoneVector<*mut Instruction, 8> {
        &raw mut (*this).forward_sequence
    }

    #[inline]
    pub unsafe fn backward_sequence(this: *mut Self) -> *mut SmallZoneVector<*mut Instruction, 8> {
        &raw mut (*this).backward_sequence
    }
}

pub trait GetTotalLatency: Sized {
    unsafe fn get_total_latency(this: *const Self, node: *const ScheduleGraphNode) -> i32;
}

impl GetTotalLatency for SchedulingQueue<{ SchedulingDirection::Backward as u8 }> {
    #[inline(always)]
    unsafe fn get_total_latency(this: *const Self, node: *const ScheduleGraphNode) -> i32 {
        SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::get_total_latency(this, node)
    }
}

impl GetTotalLatency for SchedulingQueue<{ SchedulingDirection::Forward as u8 }> {
    #[inline(always)]
    unsafe fn get_total_latency(this: *const Self, node: *const ScheduleGraphNode) -> i32 {
        SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::get_total_latency(this, node)
    }
}

pub trait GetTieBreakLatency: Sized {
    unsafe fn get_tie_break_latency(this: *const Self, node: *const ScheduleGraphNode) -> usize;
}

impl GetTieBreakLatency for SchedulingQueue<{ SchedulingDirection::Backward as u8 }> {
    #[inline(always)]
    unsafe fn get_tie_break_latency(this: *const Self, node: *const ScheduleGraphNode) -> usize {
        SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::get_tie_break_latency(this, node)
    }
}

impl GetTieBreakLatency for SchedulingQueue<{ SchedulingDirection::Forward as u8 }> {
    #[inline(always)]
    unsafe fn get_tie_break_latency(this: *const Self, node: *const ScheduleGraphNode) -> usize {
        SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::get_tie_break_latency(this, node)
    }
}

macro_rules! trace {
    ($a:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
    ($a:expr, $a_2:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2));
        }
    };
}
pub(crate) use trace;

impl ResourceAllocation {
    pub unsafe fn print_state(this: *const Self) {
        trace!(c"Free Units:\n".as_ptr());
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- Fetch".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::Fetch) as i32));
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- IntSingle".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::IntSingle) as i32));
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- IntMulti".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::IntMulti) as i32));
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- FP".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::FP) as i32));
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- Load".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::Load) as i32));
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c"- Store".as_ptr(), rt::va!());
        }
        if (*V8_FLAGS.p()).trace_turbo_instruction_scheduling.to_bool() {
            print_f(c": %d\n".as_ptr(), rt::va!(Self::get_free_units(this, ArchInstResource::Store) as i32));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvanceClosure<const DIRECTION: u8> {
    pub cycle: i32,
}

impl<const DIRECTION: u8> AdvanceClosure<DIRECTION> {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut ScheduleGraphNode) -> bool {
        (*this).cycle >= ScheduleGraphNode::start_cycle(n)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<const DIRECTION: u8, const USE_TIE_BREAKER: u8>
{
    pub this_: *mut SchedulingQueue<DIRECTION>,
}

impl<const DIRECTION: u8, const USE_TIE_BREAKER: u8>
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<DIRECTION, USE_TIE_BREAKER>
{
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut ScheduleGraphNode) -> bool {
        SchedulingQueue::<DIRECTION>::can_issue_schedule_graph_node((*this).this_, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerSchedulingQueuePopBestCandidateClosure<const DIRECTION: u8, const USE_TIE_BREAKER: u8> {
    pub this_: *mut SchedulingQueue<DIRECTION>,
}

impl<const DIRECTION: u8>
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, { UseTieBreaker::Enable as u8 }>
{
    #[inline]
    pub unsafe fn call(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool
    where
        SchedulingQueue<DIRECTION>: GetTotalLatency + GetTieBreakLatency,
    {
        if <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency((*this).this_, l)
            == <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency((*this).this_, r)
        {
            // Tie-breaking strategies.
            return <SchedulingQueue<DIRECTION> as GetTieBreakLatency>::get_tie_break_latency((*this).this_, l)
                < <SchedulingQueue<DIRECTION> as GetTieBreakLatency>::get_tie_break_latency((*this).this_, r);
        }
        <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency((*this).this_, l)
            < <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency((*this).this_, r)
    }
}

impl
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<
        { SchedulingDirection::Forward as u8 },
        { UseTieBreaker::Disable as u8 },
    >
{
    #[inline]
    pub unsafe fn call_disable(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool {
        SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::get_total_latency((*this).this_, l)
            < SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::get_total_latency((*this).this_, r)
    }
}

impl<const DIRECTION: u8, const USE_TIE_BREAKER: u8>
    container_utils::Call<*mut ScheduleGraphNode, bool, *mut ScheduleGraphNode, 0, 0, 0>
    for InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<DIRECTION, USE_TIE_BREAKER>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *mut ScheduleGraphNode) -> bool {
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2::<DIRECTION, USE_TIE_BREAKER>::call(this, c)
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool;
}

impl<const DIRECTION: u8> Call
    for InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, { UseTieBreaker::Enable as u8 }>
where
    SchedulingQueue<DIRECTION>: GetTotalLatency + GetTieBreakLatency,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool {
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure::<DIRECTION, { UseTieBreaker::Enable as u8 }>::call(
            this, l, r,
        )
    }
}

impl Call
    for InstructionSchedulerSchedulingQueuePopBestCandidateClosure<
        { SchedulingDirection::Forward as u8 },
        { UseTieBreaker::Disable as u8 },
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool {
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure::<
            { SchedulingDirection::Forward as u8 },
            { UseTieBreaker::Disable as u8 },
        >::call_disable(this, l, r)
    }
}

impl ScheduleGraphNode {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, instr: *mut Instruction, resource: ArchInstResource) {
        (*this).instr = instr;
        SmallZoneVector::<*mut Self, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).successors, zone);
        SmallZoneVector::<*mut Self, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).data_successors, zone);
        SmallZoneVector::<*mut Self, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).predecessors, zone);
        SmallZoneVector::<*mut Self, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).data_predecessors, zone);
        (*this).unscheduled_predecessors_count = 0;
        (*this).unscheduled_successor_count = 0;
        (*this).latency = InstructionScheduler::get_instruction_latency(instr);
        (*this).total_forward_latency = -1;
        (*this).total_backward_latency = -1;
        (*this).start_cycle = -1;
        (*this).resource = resource;
    }

    /// Mark the instruction represented by 'node' as a dependency of this one.
    /// The current instruction will be registered as an unscheduled predecessor
    /// of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn add_successor(this: *mut Self, node: *mut Self) {
        SmallVectorZoneAllocator::<*mut Self, 8>::push_back(&raw mut (*this).successors.base, node);
        (*node).unscheduled_predecessors_count = (*node).unscheduled_predecessors_count.wrapping_add(1);
    }

    /// Mark the current instruction as dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn add_predecessor(this: *mut Self, node: *mut Self) {
        SmallVectorZoneAllocator::<*mut Self, 8>::push_back(&raw mut (*this).predecessors.base, node);
        (*node).unscheduled_successor_count = (*node).unscheduled_successor_count.wrapping_add(1);
    }

    /// Mark the instruction represented by 'node' as a data-dependency of this
    /// one. The current instruction will be registered as an unscheduled
    /// predecessor of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn add_data_successor(this: *mut Self, node: *mut Self) {
        SmallVectorZoneAllocator::<*mut Self, 8>::push_back(&raw mut (*this).data_successors.base, node);
        Self::add_successor(this, node);
    }

    /// Mark the current instruction as data-dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn add_data_predecessor(this: *mut Self, node: *mut Self) {
        SmallVectorZoneAllocator::<*mut Self, 8>::push_back(&raw mut (*this).data_predecessors.base, node);
        Self::add_predecessor(this, node);
    }
}

impl InstructionScheduler {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, sequence: *mut InstructionSequence) {
        (*this).zone = zone;
        (*this).sequence = sequence;
        SmallZoneVector::<*mut Instruction, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).forward_sequence, zone);
        SmallZoneVector::<*mut Instruction, 8>::construct::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).backward_sequence,
            zone,
        );
        (*this).graph = ZoneVector::<*mut ScheduleGraphNode>::new(zone);
        SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::construct(
            &raw mut (*this).forward_ready_list,
            Self::get_resource_table(),
            zone,
        );
        SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::construct(
            &raw mut (*this).backward_ready_list,
            Self::get_resource_table(),
            zone,
        );
        (*this).last_side_effect_instr = std::ptr::null_mut::<ScheduleGraphNode>();
        (*this).pending_loads = ZoneVector::<*mut ScheduleGraphNode>::new(zone);
        (*this).last_deopt_or_trap = std::ptr::null_mut::<ScheduleGraphNode>();
        ZoneUnorderedMapScheduleGraphNode::construct(&raw mut (*this).operands_map, zone, 0);
    }

    pub unsafe fn start_block(this: *mut Self, rpo: RpoNumber) {
        InstructionSequence::start_block(Self::sequence(this), rpo);
    }

    pub unsafe fn end_block(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        Self::schedule(this);
        InstructionSequence::end_block_with_terminator(Self::sequence(this), rpo, terminator);
    }

    pub unsafe fn add_instruction(this: *mut Self, instr: *mut Instruction) {
        let flags = Self::get_instruction_flags(this, instr);
        // Avoid adding barriers into the graph and just schedule instead. Do the
        // same for FixedRegisterParameter which are regalloc placeholders that can't
        // be moved.
        if Self::is_barrier(this, flags) || Self::is_fixed_register_parameter(this, instr) {
            Self::schedule(this);
            InstructionSequence::add_instruction(Self::sequence(this), instr);
            return;
        }
        let resource = Self::get_instruction_resource(instr);
        let new_node = Zone::make_schedule_graph_node(Self::zone(this), Self::zone(this), instr, resource);
        // We should not have branches in the middle of a block.
        let add_dependence = InstructionSchedulerAddInstructionClosure { _empty: 0 };
        let add_data_dependence = InstructionSchedulerAddInstructionClosure_2 { _empty: 0 };
        // Make sure that instructions are not scheduled before the last
        // deoptimization or trap point when they depend on it.
        if !(*this).last_deopt_or_trap.is_null() && Self::depends_on_deopt_or_trap(this, instr, flags) {
            InstructionSchedulerAddInstructionClosure::call(
                &raw const add_dependence,
                (*this).last_deopt_or_trap,
                new_node,
            );
        }
        // Instructions with side effects and memory operations can't be
        // reordered with respect to each other.
        if Self::has_side_effect(this, flags) {
            if !(*this).last_side_effect_instr.is_null() {
                InstructionSchedulerAddInstructionClosure::call(
                    &raw const add_dependence,
                    (*this).last_side_effect_instr,
                    new_node,
                );
            }
            for load in rt::values(
                ZoneVector::<*mut ScheduleGraphNode>::begin(&raw mut (*this).pending_loads),
                ZoneVector::<*mut ScheduleGraphNode>::end(&raw mut (*this).pending_loads),
            ) {
                InstructionSchedulerAddInstructionClosure::call(&raw const add_dependence, load, new_node);
            }
            ZoneVector::<*mut ScheduleGraphNode>::clear(&raw mut (*this).pending_loads);
            (*this).last_side_effect_instr = new_node;
        } else if Self::is_load_operation(this, flags) {
            // Load operations can't be reordered with side effects instructions but
            // independent loads can be reordered with respect to each other.
            if !(*this).last_side_effect_instr.is_null() {
                InstructionSchedulerAddInstructionClosure::call(
                    &raw const add_dependence,
                    (*this).last_side_effect_instr,
                    new_node,
                );
            }
            ZoneVector::<*mut ScheduleGraphNode>::push_back(&raw mut (*this).pending_loads, &raw const new_node);
        } else if Instruction::is_deoptimize_call(instr) || Self::can_trap(this, instr) {
            // Ensure that deopts or traps are not reordered with respect to
            // side-effect instructions.
            if !(*this).last_side_effect_instr.is_null() {
                InstructionSchedulerAddInstructionClosure::call(
                    &raw const add_dependence,
                    (*this).last_side_effect_instr,
                    new_node,
                );
            }
        }
        // Update last deoptimization or trap point.
        if Instruction::is_deoptimize_call(instr) || Self::can_trap(this, instr) {
            (*this).last_deopt_or_trap = new_node;
        }
        // Look for operand dependencies.
        let mut i: usize = 0;
        while i < Instruction::input_count(instr) {
            let input = Instruction::input_at_mut(instr, i) as *const InstructionOperand;
            if (*input).is_unallocated() {
                let vreg = (*UnallocatedOperand::cast_2(input)).virtual_register();
                let it = UnorderedMapScheduleGraphNode::find(&raw mut (*this).operands_map.base, &raw const vreg);
                if !eq::<i32, *mut ScheduleGraphNode>(
                    it,
                    UnorderedMapScheduleGraphNode::end(&raw mut (*this).operands_map.base),
                ) {
                    InstructionSchedulerAddInstructionClosure_2::call(
                        &raw const add_data_dependence,
                        (*it.arrow()).second,
                        new_node,
                    );
                }
            }
            i += 1;
        }
        // Record the virtual registers defined by this instruction.
        let mut i: usize = 0;
        while i < Instruction::output_count(instr) {
            let output = Instruction::output_at_mut(instr, i) as *const InstructionOperand;
            if (*output).is_unallocated() {
                *UnorderedMapScheduleGraphNode::index_move(
                    &raw mut (*this).operands_map.base,
                    &mut (*UnallocatedOperand::cast_2(output)).virtual_register(),
                ) = new_node;
            } else if (*output).is_constant() {
                *UnorderedMapScheduleGraphNode::index_move(
                    &raw mut (*this).operands_map.base,
                    &mut (*ConstantOperand::cast_2(output)).virtual_register(),
                ) = new_node;
            }
            i += 1;
        }
        ZoneVector::<*mut ScheduleGraphNode>::push_back(&raw mut (*this).graph, &raw const new_node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerAddInstructionClosure {
    pub _empty: u8,
}

impl InstructionSchedulerAddInstructionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut ScheduleGraphNode, succ: *mut ScheduleGraphNode) {
        ScheduleGraphNode::add_successor(pred, succ);
        ScheduleGraphNode::add_predecessor(succ, pred);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerAddInstructionClosure_2 {
    pub _empty: u8,
}

impl InstructionSchedulerAddInstructionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut ScheduleGraphNode, succ: *mut ScheduleGraphNode) {
        ScheduleGraphNode::add_data_successor(pred, succ);
        ScheduleGraphNode::add_data_predecessor(succ, pred);
    }
}

impl InstructionScheduler {
    /// Perform scheduling for the current block specifying the queue type to
    /// use to determine the next best candidate.
    pub unsafe fn schedule(this: *mut Self) {
        trace!(c"Graph size: %zu\n".as_ptr(), ZoneVector::<*mut ScheduleGraphNode>::size(&raw const (*this).graph));
        if ZoneVector::<*mut ScheduleGraphNode>::size(&raw const (*this).graph) == 0 {
            return;
        }
        if ZoneVector::<*mut ScheduleGraphNode>::size(&raw const (*this).graph) == 1 {
            InstructionSequence::add_instruction(
                Self::sequence(this),
                ScheduleGraphNode::instruction(*ZoneVector::<*mut ScheduleGraphNode>::index(&raw mut (*this).graph, 0)),
            );
            Self::reset(this);
            return;
        }
        // Compute total latencies so that we can schedule the critical path first.
        Self::compute_total_latencies(this);
        let min_graph_size_for_backwards: usize = 4;
        if ZoneVector::<*mut ScheduleGraphNode>::size(&raw const (*this).graph) >= min_graph_size_for_backwards
            && (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling.to_bool()
        {
            let forward_cycles = Self::schedule_forward::<{ UseTieBreaker::Enable as u8 }>(this);
            let backward_cycles = Self::schedule_backward(this);
            if forward_cycles <= backward_cycles {
                trace!(c"Selecting forward, saves %d cycles.\n".as_ptr(), backward_cycles.wrapping_sub(forward_cycles));
                for_each::<*mut *mut Instruction, InstructionSchedulerScheduleClosure_2>(
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::begin(
                        Self::forward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                    ),
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::end(
                        Self::forward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                    ),
                    InstructionSchedulerScheduleClosure_2 { this_: this },
                );
            } else {
                trace!(
                    c"Selecting backward, saves %d cycles.\n".as_ptr(),
                    forward_cycles.wrapping_sub(backward_cycles)
                );
                for_each::<reverse_iterator<*mut *mut Instruction>, InstructionSchedulerScheduleClosure>(
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::rbegin(
                        Self::backward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                    ),
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::rend(
                        Self::backward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                    ),
                    InstructionSchedulerScheduleClosure { this_: this },
                );
            }
        } else {
            // Only perform forward scheduling, with the experimental flag governing
            // whether we use the tie-breaking heuristic.
            if (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling.to_bool() {
                Self::schedule_forward::<{ UseTieBreaker::Enable as u8 }>(this);
            } else {
                Self::schedule_forward::<{ UseTieBreaker::Disable as u8 }>(this);
            }
            for_each::<*mut *mut Instruction, InstructionSchedulerScheduleClosure_3>(
                SmallVectorZoneAllocator::<*mut Instruction, 8>::begin(
                    Self::forward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                ),
                SmallVectorZoneAllocator::<*mut Instruction, 8>::end(
                    Self::forward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>
                ),
                InstructionSchedulerScheduleClosure_3 { this_: this },
            );
        }
        Self::reset(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure_2 {
    pub this_: *mut InstructionScheduler,
}

impl InstructionSchedulerScheduleClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::add_instruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure {
    pub this_: *mut InstructionScheduler,
}

impl InstructionSchedulerScheduleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::add_instruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure_3 {
    pub this_: *mut InstructionScheduler,
}

impl InstructionSchedulerScheduleClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::add_instruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

impl builtins_array_gen::Call<*mut Instruction, ()> for InstructionSchedulerScheduleClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSchedulerScheduleClosure_2::call(this, inst)
    }
}

impl builtins_array_gen::Call<*mut Instruction, ()> for InstructionSchedulerScheduleClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, inst: *mut Instruction) { InstructionSchedulerScheduleClosure::call(this, inst) }
}

impl builtins_array_gen::Call<*mut Instruction, ()> for InstructionSchedulerScheduleClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSchedulerScheduleClosure_3::call(this, inst)
    }
}

impl InstructionScheduler {
    /// Reset own state.
    pub unsafe fn reset(this: *mut Self) {
        ZoneVector::<*mut ScheduleGraphNode>::clear(&raw mut (*this).graph);
        UnorderedMapScheduleGraphNode::clear(&raw mut (*this).operands_map.base);
        ZoneVector::<*mut ScheduleGraphNode>::clear(&raw mut (*this).pending_loads);
        (*this).last_deopt_or_trap = std::ptr::null_mut::<ScheduleGraphNode>();
        (*this).last_side_effect_instr = std::ptr::null_mut::<ScheduleGraphNode>();
        SmallVectorZoneAllocator::<*mut Instruction, 8>::clear(&raw mut (*this).forward_sequence.base);
        SmallVectorZoneAllocator::<*mut Instruction, 8>::clear(&raw mut (*this).backward_sequence.base);
    }

    /// Perform forward scheduling for the current block.
    pub unsafe fn schedule_forward<const USE_TIE_BREAKER: u8>(this: *mut Self) -> i32
    where
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<
            { SchedulingDirection::Forward as u8 },
            USE_TIE_BREAKER,
        >: Call,
    {
        trace!(c"Trying forward scheduling\n".as_ptr());
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(
            ZoneVector::<*mut ScheduleGraphNode>::begin(&raw mut (*this).graph),
            ZoneVector::<*mut ScheduleGraphNode>::end(&raw mut (*this).graph),
        ) {
            if !ScheduleGraphNode::has_unscheduled_predecessor(node) {
                SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::add_ready(
                    &raw mut (*this).forward_ready_list,
                    node,
                );
            }
        }
        // Go through the ready list and schedule the instructions.
        let mut cycle: i32 = 0;
        while !SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::is_empty(
            &raw const (*this).forward_ready_list,
        ) {
            while !SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::is_ready_empty(
                &raw const (*this).forward_ready_list,
            ) {
                trace!(c"Cycle: %d\n".as_ptr(), cycle);
                let candidate = SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::pop_best_candidate::<
                    USE_TIE_BREAKER,
                >(&raw mut (*this).forward_ready_list, cycle);
                if !candidate.is_null() {
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::push_back(
                        Self::forward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>,
                        ScheduleGraphNode::instruction(candidate),
                    );
                    let range = ScheduleGraphNode::successors(candidate);
                    for successor in rt::values(
                        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(
                            range as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                        ),
                        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                            range as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                        ),
                    ) {
                        ScheduleGraphNode::drop_unscheduled_predecessor(successor);
                        ScheduleGraphNode::set_start_cycle(
                            successor,
                            ScheduleGraphNode::start_cycle(successor)
                                .max(cycle.wrapping_add(ScheduleGraphNode::latency(candidate))),
                        );
                        if !ScheduleGraphNode::has_unscheduled_predecessor(successor) {
                            SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::add_node(
                                &raw mut (*this).forward_ready_list,
                                successor,
                            );
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            SchedulingQueue::<{ SchedulingDirection::Forward as u8 }>::advance(
                &raw mut (*this).forward_ready_list,
                cycle,
            );
        }
        cycle
    }

    /// Perform backwardscheduling for the current block.
    pub unsafe fn schedule_backward(this: *mut Self) -> i32 {
        trace!(c"Trying backward scheduling\n".as_ptr());
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(
            ZoneVector::<*mut ScheduleGraphNode>::begin(&raw mut (*this).graph),
            ZoneVector::<*mut ScheduleGraphNode>::end(&raw mut (*this).graph),
        ) {
            // Ensure we reset this after trying forward!
            ScheduleGraphNode::set_start_cycle(node, -1);
            if !ScheduleGraphNode::has_unscheduled_successor(node) {
                SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::add_ready(
                    &raw mut (*this).backward_ready_list,
                    node,
                );
            }
        }
        let mut cycle: i32 = 0;
        while !SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::is_empty(
            &raw const (*this).backward_ready_list,
        ) {
            while !SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::is_ready_empty(
                &raw const (*this).backward_ready_list,
            ) {
                trace!(c"Cycle: %d\n".as_ptr(), cycle);
                let candidate = SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::pop_best_candidate::<
                    { UseTieBreaker::Enable as u8 },
                >(&raw mut (*this).backward_ready_list, cycle);
                if !candidate.is_null() {
                    SmallVectorZoneAllocator::<*mut Instruction, 8>::push_back(
                        Self::backward_sequence(this) as *mut SmallVectorZoneAllocator<*mut Instruction, 8>,
                        ScheduleGraphNode::instruction(candidate),
                    );
                    let range = ScheduleGraphNode::predecessors(candidate);
                    for predecessor in rt::values(
                        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(
                            range as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                        ),
                        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                            range as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                        ),
                    ) {
                        ScheduleGraphNode::drop_unscheduled_successor(predecessor);
                        ScheduleGraphNode::set_start_cycle(
                            predecessor,
                            ScheduleGraphNode::start_cycle(predecessor)
                                .max(cycle.wrapping_add(ScheduleGraphNode::latency(predecessor))),
                        );
                        if !ScheduleGraphNode::has_unscheduled_successor(predecessor) {
                            SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::add_node(
                                &raw mut (*this).backward_ready_list,
                                predecessor,
                            );
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            SchedulingQueue::<{ SchedulingDirection::Backward as u8 }>::advance(
                &raw mut (*this).backward_ready_list,
                cycle,
            );
        }
        cycle
    }

    pub unsafe fn get_instruction_flags(this: *const Self, instr: *const Instruction) -> i32 {
        match Instruction::arch_opcode(instr) {
            // Despite its name this opcode will produce a
            // reference to a frame slot, so it is not affected
            // by the arm64 dual stack issues mentioned below.
            ArchOpcode::ArchNop
            | ArchOpcode::ArchPause
            | ArchOpcode::ArchStackCheckOffset
            | ArchOpcode::ArchFramePointer
            | ArchOpcode::ArchParentFramePointer
            | ArchOpcode::ArchRootPointer
            | ArchOpcode::ArchStackSlot
            | ArchOpcode::ArchComment
            | ArchOpcode::ArchDeoptimize
            | ArchOpcode::ArchJmp
            | ArchOpcode::ArchBinarySearchSwitch
            | ArchOpcode::ArchRet
            | ArchOpcode::ArchTableSwitch => ArchOpcodeFlags::NoOpcodeFlags as i32,
            ArchOpcode::ArchTruncateDoubleToI
            | ArchOpcode::Ieee754Float64Acos
            | ArchOpcode::Ieee754Float64Acosh
            | ArchOpcode::Ieee754Float64Asin
            | ArchOpcode::Ieee754Float64Asinh
            | ArchOpcode::Ieee754Float64Atan
            | ArchOpcode::Ieee754Float64Atanh
            | ArchOpcode::Ieee754Float64Atan2
            | ArchOpcode::Ieee754Float64Cbrt
            | ArchOpcode::Ieee754Float64Cos
            | ArchOpcode::Ieee754Float64Cosh
            | ArchOpcode::Ieee754Float64Exp
            | ArchOpcode::Ieee754Float64Expm1
            | ArchOpcode::Ieee754Float64Log
            | ArchOpcode::Ieee754Float64Log1p
            | ArchOpcode::Ieee754Float64Log10
            | ArchOpcode::Ieee754Float64Log2
            | ArchOpcode::Ieee754Float64Pow
            | ArchOpcode::Ieee754Float64Sin
            | ArchOpcode::Ieee754Float64Sinh
            | ArchOpcode::Ieee754Float64Tan
            | ArchOpcode::Ieee754Float64Tanh => ArchOpcodeFlags::NoOpcodeFlags as i32,
            ArchOpcode::ArchStackPointerGreaterThan => {
                // The ArchStackPointerGreaterThan instruction loads the current stack
                // pointer value and must not be reordered with instructions with side
                // effects.
                ArchOpcodeFlags::IsLoadOperation as i32
            }
            ArchOpcode::ArchStackPointer | ArchOpcode::ArchSetStackPointer => {
                // Instructions that load or set the stack pointer must not be reordered
                // with instructions with side effects or with each other.
                ArchOpcodeFlags::HasSideEffect as i32
            }
            ArchOpcode::ArchTrap => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::ArchLoadTrustedPointer => {
                // May trap.
                ArchOpcodeFlags::IsLoadOperation as i32 | ArchOpcodeFlags::HasSideEffect as i32
            }
            ArchOpcode::ArchPrepareCallCFunction
            | ArchOpcode::ArchPrepareTailCall
            | ArchOpcode::ArchTailCallCodeObject
            | ArchOpcode::ArchTailCallAddress
            | ArchOpcode::ArchTailCallWasm
            | ArchOpcode::ArchTailCallWasmIndirect
            | ArchOpcode::ArchAbortCSADcheck => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::ArchDebugBreak => ArchOpcodeFlags::IsBarrier as i32,
            ArchOpcode::ArchSaveCallerRegisters | ArchOpcode::ArchRestoreCallerRegisters => {
                ArchOpcodeFlags::IsBarrier as i32
            }
            ArchOpcode::ArchCallCFunction
            | ArchOpcode::ArchCallCodeObject
            | ArchOpcode::ArchCallJSFunction
            | ArchOpcode::ArchCallWasmFunction
            | ArchOpcode::ArchCallWasmFunctionIndirect
            | ArchOpcode::ArchCallBuiltinPointer => {
                // Calls can cause GC and GC may relocate objects. If a pure instruction
                // operates on a tagged pointer that was cast to a word then it may be
                // incorrect to move the instruction across the call. Hence we mark all
                // (non-tail-)calls as barriers.
                ArchOpcodeFlags::IsBarrier as i32
            }
            ArchOpcode::ArchStoreWithWriteBarrier
            | ArchOpcode::ArchAtomicStoreWithWriteBarrier
            | ArchOpcode::ArchStoreTrustedWithWriteBarrier => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::ArchStoreSkippedWriteBarrier
            | ArchOpcode::ArchAtomicStoreSkippedWriteBarrier
            | ArchOpcode::ArchStoreTrustedSkippedWriteBarrier => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::AtomicLoadInt8
            | ArchOpcode::AtomicLoadUint8
            | ArchOpcode::AtomicLoadInt16
            | ArchOpcode::AtomicLoadUint16
            | ArchOpcode::AtomicLoadWord32 => ArchOpcodeFlags::IsLoadOperation as i32,
            ArchOpcode::AtomicStoreWord8 | ArchOpcode::AtomicStoreWord16 | ArchOpcode::AtomicStoreWord32 => {
                ArchOpcodeFlags::HasSideEffect as i32
            }
            ArchOpcode::AtomicExchangeInt8
            | ArchOpcode::AtomicExchangeUint8
            | ArchOpcode::AtomicExchangeInt16
            | ArchOpcode::AtomicExchangeUint16
            | ArchOpcode::AtomicExchangeWord32
            | ArchOpcode::AtomicExchangeWithWriteBarrier
            | ArchOpcode::AtomicCompareExchangeInt8
            | ArchOpcode::AtomicCompareExchangeUint8
            | ArchOpcode::AtomicCompareExchangeInt16
            | ArchOpcode::AtomicCompareExchangeUint16
            | ArchOpcode::AtomicCompareExchangeWord32
            | ArchOpcode::AtomicCompareExchangeWithWriteBarrier
            | ArchOpcode::AtomicAddInt8
            | ArchOpcode::AtomicAddUint8
            | ArchOpcode::AtomicAddInt16
            | ArchOpcode::AtomicAddUint16
            | ArchOpcode::AtomicAddWord32
            | ArchOpcode::AtomicSubInt8
            | ArchOpcode::AtomicSubUint8
            | ArchOpcode::AtomicSubInt16
            | ArchOpcode::AtomicSubUint16
            | ArchOpcode::AtomicSubWord32
            | ArchOpcode::AtomicAndInt8
            | ArchOpcode::AtomicAndUint8
            | ArchOpcode::AtomicAndInt16
            | ArchOpcode::AtomicAndUint16
            | ArchOpcode::AtomicAndWord32
            | ArchOpcode::AtomicOrInt8
            | ArchOpcode::AtomicOrUint8
            | ArchOpcode::AtomicOrInt16
            | ArchOpcode::AtomicOrUint16
            | ArchOpcode::AtomicOrWord32
            | ArchOpcode::AtomicXorInt8
            | ArchOpcode::AtomicXorUint8
            | ArchOpcode::AtomicXorInt16
            | ArchOpcode::AtomicXorUint16
            | ArchOpcode::AtomicXorWord32 => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::X64F64x2PromoteLowF32x4
            | ArchOpcode::X64Movb
            | ArchOpcode::X64Movdqu
            | ArchOpcode::X64Movl
            | ArchOpcode::X64Movq
            | ArchOpcode::X64Movsd
            | ArchOpcode::X64Movss
            | ArchOpcode::X64Movsh
            | ArchOpcode::X64Movsxbl
            | ArchOpcode::X64Movsxbq
            | ArchOpcode::X64Movsxlq
            | ArchOpcode::X64Movsxwl
            | ArchOpcode::X64Movsxwq
            | ArchOpcode::X64Movw
            | ArchOpcode::X64Movzxbl
            | ArchOpcode::X64Movzxbq
            | ArchOpcode::X64Movzxwl
            | ArchOpcode::X64Movzxwq
            | ArchOpcode::X64Pextrb
            | ArchOpcode::X64Pextrw
            | ArchOpcode::X64Pinsrb
            | ArchOpcode::X64Pinsrd
            | ArchOpcode::X64Pinsrq
            | ArchOpcode::X64Pinsrw
            | ArchOpcode::X64S128Load16Splat
            | ArchOpcode::X64S128Load16x4S
            | ArchOpcode::X64S128Load16x4U
            | ArchOpcode::X64S128Load32Splat
            | ArchOpcode::X64S128Load32x2S
            | ArchOpcode::X64S128Load32x2U
            | ArchOpcode::X64S128Load64Splat
            | ArchOpcode::X64S128Load8Splat
            | ArchOpcode::X64S128Load8x8S
            | ArchOpcode::X64S128Load8x8U
            | ArchOpcode::X64S128Store32Lane
            | ArchOpcode::X64S128Store64Lane
            | ArchOpcode::X64Word64AtomicStoreWord64
            | ArchOpcode::X64Word64AtomicAddUint64
            | ArchOpcode::X64Word64AtomicSubUint64
            | ArchOpcode::X64Word64AtomicAndUint64
            | ArchOpcode::X64Word64AtomicOrUint64
            | ArchOpcode::X64Word64AtomicXorUint64
            | ArchOpcode::X64Word64AtomicExchangeUint64
            | ArchOpcode::X64Word64AtomicCompareExchangeUint64
            | ArchOpcode::X64Movdqu256
            | ArchOpcode::X64MovqDecompressTaggedSigned
            | ArchOpcode::X64MovqDecompressTagged
            | ArchOpcode::X64MovqCompressTagged
            | ArchOpcode::X64MovqDecompressProtected
            | ArchOpcode::X64S256Load8Splat
            | ArchOpcode::X64S256Load16Splat
            | ArchOpcode::X64S256Load32Splat
            | ArchOpcode::X64S256Load64Splat
            | ArchOpcode::X64S256Load8x16S
            | ArchOpcode::X64S256Load8x16U
            | ArchOpcode::X64S256Load8x8U
            | ArchOpcode::X64S256Load16x8S
            | ArchOpcode::X64S256Load16x8U
            | ArchOpcode::X64S256Load32x4S
            | ArchOpcode::X64S256Load32x4U
            | ArchOpcode::SSEFloat32Add
            | ArchOpcode::SSEFloat32Sub
            | ArchOpcode::SSEFloat32Mul
            | ArchOpcode::SSEFloat32Div
            | ArchOpcode::SSEFloat64Add
            | ArchOpcode::SSEFloat64Sub
            | ArchOpcode::SSEFloat64Mul
            | ArchOpcode::SSEFloat64Div
            | ArchOpcode::AVXFloat32Add
            | ArchOpcode::AVXFloat32Sub
            | ArchOpcode::AVXFloat32Mul
            | ArchOpcode::AVXFloat32Div
            | ArchOpcode::AVXFloat64Add
            | ArchOpcode::AVXFloat64Sub
            | ArchOpcode::AVXFloat64Mul
            | ArchOpcode::AVXFloat64Div
            | ArchOpcode::X64Add
            | ArchOpcode::X64Add64_3
            | ArchOpcode::X64Add128
            | ArchOpcode::X64Add32
            | ArchOpcode::X64Sub128
            | ArchOpcode::X64And
            | ArchOpcode::X64And32
            | ArchOpcode::X64Cmp
            | ArchOpcode::X64Cmp32
            | ArchOpcode::X64Cmp16
            | ArchOpcode::X64Cmp8
            | ArchOpcode::X64Test
            | ArchOpcode::X64Test32
            | ArchOpcode::X64Test16
            | ArchOpcode::X64Test8
            | ArchOpcode::X64Or
            | ArchOpcode::X64Or32
            | ArchOpcode::X64Xor
            | ArchOpcode::X64Xor32
            | ArchOpcode::X64Sub
            | ArchOpcode::X64Sub32
            | ArchOpcode::X64Imul
            | ArchOpcode::X64ImulWide
            | ArchOpcode::X64UmulWide
            | ArchOpcode::X64Imul32
            | ArchOpcode::X64ImulHigh32
            | ArchOpcode::X64UmulHigh32
            | ArchOpcode::X64Idiv
            | ArchOpcode::X64Idiv32
            | ArchOpcode::X64Udiv
            | ArchOpcode::X64Udiv32
            | ArchOpcode::X64Not
            | ArchOpcode::X64Not32
            | ArchOpcode::X64Neg
            | ArchOpcode::X64Neg32
            | ArchOpcode::X64Shl
            | ArchOpcode::X64Shl32
            | ArchOpcode::X64Shr
            | ArchOpcode::X64Shr32
            | ArchOpcode::X64Sar
            | ArchOpcode::X64Sar32
            | ArchOpcode::X64Rol
            | ArchOpcode::X64Rol32
            | ArchOpcode::X64Ror
            | ArchOpcode::X64Ror32
            | ArchOpcode::X64Lzcnt
            | ArchOpcode::X64Lzcnt32
            | ArchOpcode::X64Tzcnt
            | ArchOpcode::X64Tzcnt32
            | ArchOpcode::X64Popcnt
            | ArchOpcode::X64Popcnt32
            | ArchOpcode::X64Bswap
            | ArchOpcode::X64Bswap32
            | ArchOpcode::X64MFence
            | ArchOpcode::X64LFence
            | ArchOpcode::SSEFloat32Cmp
            | ArchOpcode::SSEFloat32Sqrt
            | ArchOpcode::SSEFloat32ToFloat64
            | ArchOpcode::SSEFloat32ToInt32
            | ArchOpcode::SSEFloat32ToUint32
            | ArchOpcode::SSEFloat32Round
            | ArchOpcode::SSEFloat64Cmp
            | ArchOpcode::SSEFloat64Mod
            | ArchOpcode::SSEFloat64Sqrt
            | ArchOpcode::SSEFloat64Round
            | ArchOpcode::SSEFloat32Max
            | ArchOpcode::SSEFloat64Max
            | ArchOpcode::SSEFloat32Min
            | ArchOpcode::SSEFloat64Min
            | ArchOpcode::SSEFloat64ToFloat32
            | ArchOpcode::SSEFloat64ToFloat16RawBits
            | ArchOpcode::SSEFloat16RawBitsToFloat64
            | ArchOpcode::SSEFloat64ToInt32
            | ArchOpcode::SSEFloat64ToUint32
            | ArchOpcode::SSEFloat32ToInt64
            | ArchOpcode::SSEFloat64ToInt64
            | ArchOpcode::SSEFloat32ToUint64
            | ArchOpcode::SSEFloat64ToUint64
            | ArchOpcode::SSEInt32ToFloat64
            | ArchOpcode::SSEInt32ToFloat32
            | ArchOpcode::SSEInt64ToFloat32
            | ArchOpcode::SSEInt64ToFloat64
            | ArchOpcode::SSEUint64ToFloat32
            | ArchOpcode::SSEUint64ToFloat64
            | ArchOpcode::SSEUint32ToFloat64
            | ArchOpcode::SSEUint32ToFloat32
            | ArchOpcode::SSEFloat64ExtractLowWord32
            | ArchOpcode::SSEFloat64ExtractHighWord32
            | ArchOpcode::SSEFloat64InsertLowWord32
            | ArchOpcode::SSEFloat64InsertHighWord32
            | ArchOpcode::SSEFloat64LoadLowWord32
            | ArchOpcode::SSEFloat64SilenceNaN
            | ArchOpcode::AVXFloat32Cmp
            | ArchOpcode::AVXFloat64Cmp
            | ArchOpcode::X64Float64Abs
            | ArchOpcode::X64Float64Neg
            | ArchOpcode::X64Float32Abs
            | ArchOpcode::X64Float32Neg
            | ArchOpcode::X64MovqStoreTrustedPointer
            | ArchOpcode::X64MovqEncodeSandboxedPointer
            | ArchOpcode::X64MovqDecodeSandboxedPointer
            | ArchOpcode::X64BitcastFI
            | ArchOpcode::X64BitcastDL
            | ArchOpcode::X64BitcastIF
            | ArchOpcode::X64BitcastLD
            | ArchOpcode::X64Lea32
            | ArchOpcode::X64Lea
            | ArchOpcode::X64Dec32
            | ArchOpcode::X64Inc32
            | ArchOpcode::X64Push
            | ArchOpcode::X64Poke
            | ArchOpcode::X64Peek
            | ArchOpcode::X64Cvttps2dq
            | ArchOpcode::X64Cvttpd2dq
            | ArchOpcode::X64I32x4TruncF64x2UZero
            | ArchOpcode::X64I32x4TruncF32x4U
            | ArchOpcode::X64I32x8TruncF32x8U
            | ArchOpcode::X64FSplat
            | ArchOpcode::X64FExtractLane
            | ArchOpcode::X64FReplaceLane
            | ArchOpcode::X64FAbs
            | ArchOpcode::X64FNeg
            | ArchOpcode::X64FSqrt
            | ArchOpcode::X64FAdd
            | ArchOpcode::X64FSub
            | ArchOpcode::X64FMul
            | ArchOpcode::X64FDiv
            | ArchOpcode::X64FMin
            | ArchOpcode::X64FMax
            | ArchOpcode::X64FEq
            | ArchOpcode::X64FNe
            | ArchOpcode::X64FLt
            | ArchOpcode::X64FLe
            | ArchOpcode::X64F64x2Qfma
            | ArchOpcode::X64F64x2Qfms
            | ArchOpcode::X64Minpd
            | ArchOpcode::X64Maxpd
            | ArchOpcode::X64F64x2Round
            | ArchOpcode::X64F64x2ConvertLowI32x4S
            | ArchOpcode::X64F64x2ConvertLowI32x4U
            | ArchOpcode::X64F32x4SConvertI32x4
            | ArchOpcode::X64F32x8SConvertI32x8
            | ArchOpcode::X64F32x4UConvertI32x4
            | ArchOpcode::X64F32x8UConvertI32x8
            | ArchOpcode::X64F32x4Qfma
            | ArchOpcode::X64F32x4Qfms
            | ArchOpcode::X64Minps
            | ArchOpcode::X64Maxps
            | ArchOpcode::X64F32x4Round
            | ArchOpcode::X64F32x4DemoteF64x2Zero
            | ArchOpcode::X64F16x8Round
            | ArchOpcode::X64I16x8SConvertF16x8
            | ArchOpcode::X64I16x8UConvertF16x8
            | ArchOpcode::X64F16x8SConvertI16x8
            | ArchOpcode::X64F16x8UConvertI16x8
            | ArchOpcode::X64F16x8DemoteF32x4Zero
            | ArchOpcode::X64F16x8DemoteF64x2Zero
            | ArchOpcode::X64F32x4PromoteLowF16x8
            | ArchOpcode::X64F16x8Qfma
            | ArchOpcode::X64F16x8Qfms
            | ArchOpcode::X64Minph
            | ArchOpcode::X64Maxph
            | ArchOpcode::X64ISplat
            | ArchOpcode::X64IExtractLane
            | ArchOpcode::X64IAbs
            | ArchOpcode::X64INeg
            | ArchOpcode::X64IBitMask
            | ArchOpcode::X64IShl
            | ArchOpcode::X64IShrS
            | ArchOpcode::X64IAdd
            | ArchOpcode::X64ISub
            | ArchOpcode::X64IMul
            | ArchOpcode::X64IEq
            | ArchOpcode::X64IGtS
            | ArchOpcode::X64IGeS
            | ArchOpcode::X64INe
            | ArchOpcode::X64IShrU
            | ArchOpcode::X64I64x2ExtMulLowI32x4S
            | ArchOpcode::X64I64x2ExtMulHighI32x4S
            | ArchOpcode::X64I64x2ExtMulLowI32x4U
            | ArchOpcode::X64I64x2ExtMulHighI32x4U
            | ArchOpcode::X64I64x2SConvertI32x4Low
            | ArchOpcode::X64I64x2SConvertI32x4High
            | ArchOpcode::X64I64x4SConvertI32x4
            | ArchOpcode::X64I64x2UConvertI32x4Low
            | ArchOpcode::X64I64x2UConvertI32x4High
            | ArchOpcode::X64I64x4UConvertI32x4
            | ArchOpcode::X64I32x4SConvertF32x4
            | ArchOpcode::X64I32x8SConvertF32x8
            | ArchOpcode::X64I32x4SConvertI16x8Low
            | ArchOpcode::X64I32x4SConvertI16x8High
            | ArchOpcode::X64I32x8SConvertI16x8
            | ArchOpcode::X64IMinS
            | ArchOpcode::X64IMaxS
            | ArchOpcode::X64I32x4UConvertF32x4
            | ArchOpcode::X64I32x8UConvertF32x8
            | ArchOpcode::X64I32x4UConvertI16x8Low
            | ArchOpcode::X64I32x4UConvertI16x8High
            | ArchOpcode::X64I32x8UConvertI16x8
            | ArchOpcode::X64IMinU
            | ArchOpcode::X64IMaxU
            | ArchOpcode::X64IGtU
            | ArchOpcode::X64IGeU
            | ArchOpcode::X64I32x4DotI16x8S
            | ArchOpcode::X64I32x8DotI16x16S
            | ArchOpcode::X64I32x4DotI8x16I7x16AddS
            | ArchOpcode::X64I32x4ExtMulLowI16x8S
            | ArchOpcode::X64I32x4ExtMulHighI16x8S
            | ArchOpcode::X64I32x4ExtMulLowI16x8U
            | ArchOpcode::X64I32x4ExtMulHighI16x8U
            | ArchOpcode::X64I32x4ExtAddPairwiseI16x8S
            | ArchOpcode::X64I32x8ExtAddPairwiseI16x16S
            | ArchOpcode::X64I32x4ExtAddPairwiseI16x8U
            | ArchOpcode::X64I32x8ExtAddPairwiseI16x16U
            | ArchOpcode::X64I32x4TruncSatF64x2SZero
            | ArchOpcode::X64I32x4TruncSatF64x2UZero
            | ArchOpcode::X64I32X4ShiftZeroExtendI8x16
            | ArchOpcode::X64IExtractLaneS
            | ArchOpcode::X64I16x8SConvertI8x16Low
            | ArchOpcode::X64I16x8SConvertI8x16High
            | ArchOpcode::X64I16x16SConvertI8x16
            | ArchOpcode::X64I16x8SConvertI32x4
            | ArchOpcode::X64I16x16SConvertI32x8
            | ArchOpcode::X64IAddSatS
            | ArchOpcode::X64ISubSatS
            | ArchOpcode::X64I16x8UConvertI8x16Low
            | ArchOpcode::X64I16x8UConvertI8x16High
            | ArchOpcode::X64I16x16UConvertI8x16
            | ArchOpcode::X64I16x8UConvertI32x4
            | ArchOpcode::X64I16x16UConvertI32x8
            | ArchOpcode::X64IAddSatU
            | ArchOpcode::X64ISubSatU
            | ArchOpcode::X64IRoundingAverageU
            | ArchOpcode::X64I16x8ExtMulLowI8x16S
            | ArchOpcode::X64I16x8ExtMulHighI8x16S
            | ArchOpcode::X64I16x8ExtMulLowI8x16U
            | ArchOpcode::X64I16x8ExtMulHighI8x16U
            | ArchOpcode::X64I16x8ExtAddPairwiseI8x16S
            | ArchOpcode::X64I16x16ExtAddPairwiseI8x32S
            | ArchOpcode::X64I16x8ExtAddPairwiseI8x16U
            | ArchOpcode::X64I16x16ExtAddPairwiseI8x32U
            | ArchOpcode::X64I16x8Q15MulRSatS
            | ArchOpcode::X64I16x8RelaxedQ15MulRS
            | ArchOpcode::X64I16x8DotI8x16I7x16S
            | ArchOpcode::X64I8x16SConvertI16x8
            | ArchOpcode::X64I8x32SConvertI16x16
            | ArchOpcode::X64I8x16UConvertI16x8
            | ArchOpcode::X64I8x32UConvertI16x16
            | ArchOpcode::X64S128Const
            | ArchOpcode::X64S256Const
            | ArchOpcode::X64SZero
            | ArchOpcode::X64SAllOnes
            | ArchOpcode::X64SNot
            | ArchOpcode::X64SAnd
            | ArchOpcode::X64SOr
            | ArchOpcode::X64SXor
            | ArchOpcode::X64SSelect
            | ArchOpcode::X64SAndNot
            | ArchOpcode::X64I8x16Swizzle
            | ArchOpcode::X64I8x16Shuffle
            | ArchOpcode::X64Vpshufd
            | ArchOpcode::X64I8x16Popcnt
            | ArchOpcode::X64Shufps
            | ArchOpcode::X64S32x4Rotate
            | ArchOpcode::X64S32x4Swizzle
            | ArchOpcode::X64S32x4Shuffle
            | ArchOpcode::X64S16x8Blend
            | ArchOpcode::X64S16x8HalfShuffle1
            | ArchOpcode::X64S16x8HalfShuffle2
            | ArchOpcode::X64S8x16Alignr
            | ArchOpcode::X64S16x8Dup
            | ArchOpcode::X64S8x16Dup
            | ArchOpcode::X64S16x8UnzipHigh
            | ArchOpcode::X64S16x8UnzipLow
            | ArchOpcode::X64S8x16UnzipHigh
            | ArchOpcode::X64S8x16UnzipLow
            | ArchOpcode::X64S64x2UnpackHigh
            | ArchOpcode::X64S32x4UnpackHigh
            | ArchOpcode::X64S16x8UnpackHigh
            | ArchOpcode::X64S8x16UnpackHigh
            | ArchOpcode::X64S32x8UnpackHigh
            | ArchOpcode::X64S64x2UnpackLow
            | ArchOpcode::X64S32x4UnpackLow
            | ArchOpcode::X64S16x8UnpackLow
            | ArchOpcode::X64S8x16UnpackLow
            | ArchOpcode::X64S32x8UnpackLow
            | ArchOpcode::X64S8x16TransposeLow
            | ArchOpcode::X64S8x16TransposeHigh
            | ArchOpcode::X64S8x8Reverse
            | ArchOpcode::X64S8x4Reverse
            | ArchOpcode::X64S8x2Reverse
            | ArchOpcode::X64V128AnyTrue
            | ArchOpcode::X64IAllTrue
            | ArchOpcode::X64Blendvpd
            | ArchOpcode::X64Blendvps
            | ArchOpcode::X64Pblendvb
            | ArchOpcode::X64I64x4ExtMulI32x4S
            | ArchOpcode::X64I64x4ExtMulI32x4U
            | ArchOpcode::X64I32x8ExtMulI16x8S
            | ArchOpcode::X64I32x8ExtMulI16x8U
            | ArchOpcode::X64I16x16ExtMulI8x16S
            | ArchOpcode::X64I16x16ExtMulI8x16U
            | ArchOpcode::X64TraceInstruction
            | ArchOpcode::X64F32x8Pmin
            | ArchOpcode::X64F32x8Pmax
            | ArchOpcode::X64F64x4Pmin
            | ArchOpcode::X64F64x4Pmax
            | ArchOpcode::X64ExtractF128
            | ArchOpcode::X64F32x8Qfma
            | ArchOpcode::X64F32x8Qfms
            | ArchOpcode::X64F64x4Qfma
            | ArchOpcode::X64F64x4Qfms
            | ArchOpcode::X64InsertI128
            | ArchOpcode::X64I32x8DotI8x32I7x32AddS
            | ArchOpcode::X64I16x16DotI8x32I7x32S
            | ArchOpcode::X64F32x8Round => Self::get_target_instruction_flags(this, instr),
        }
    }

    pub unsafe fn compute_total_latencies(this: *mut Self) {
        let range = reversed::<
            *mut ZoneVector<*mut ScheduleGraphNode>,
            reverse_iterator<*mut *mut ScheduleGraphNode>,
            ZoneVector<*mut ScheduleGraphNode>,
        >(&raw mut (*this).graph);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<*mut ScheduleGraphNode>(begin, end) {
            let node = *begin.deref();
            let mut max_latency: i32 = 0;
            let range_2 = ScheduleGraphNode::successors(node);
            for successor in rt::values(
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(
                    range_2 as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                ),
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                    range_2 as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                ),
            ) {
                if ScheduleGraphNode::total_forward_latency(successor) > max_latency {
                    max_latency = ScheduleGraphNode::total_forward_latency(successor);
                }
            }
            ScheduleGraphNode::set_total_forward_latency(
                node,
                max_latency.wrapping_add(ScheduleGraphNode::latency(node)),
            );
            reverse_iterator::<*mut *mut ScheduleGraphNode>::inc_3(&raw mut begin);
        }
        // Only do backwards scheduling with the experimental feature.
        if (*V8_FLAGS.p()).experimental_turbo_instruction_scheduling.to_bool() {
            for node in rt::values(
                ZoneVector::<*mut ScheduleGraphNode>::begin(&raw mut (*this).graph),
                ZoneVector::<*mut ScheduleGraphNode>::end(&raw mut (*this).graph),
            ) {
                let mut max_latency: i32 = 0;
                let range_2 = ScheduleGraphNode::predecessors(node);
                for predecessor in rt::values(
                    SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(
                        range_2 as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                    ),
                    SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                        range_2 as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                    ),
                ) {
                    if ScheduleGraphNode::total_backward_latency(predecessor) > max_latency {
                        max_latency = ScheduleGraphNode::total_backward_latency(predecessor);
                    }
                }
                ScheduleGraphNode::set_total_backward_latency(
                    node,
                    max_latency.wrapping_add(ScheduleGraphNode::latency(node)),
                );
            }
        }
    }
}
