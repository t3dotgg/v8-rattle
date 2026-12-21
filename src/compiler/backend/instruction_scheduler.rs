// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-scheduler.cc, src/compiler/backend/instruction-scheduler.h

use crate::lib::algorithm::{
    CallWithValueAndValueAndValue, copy_if_schedule_graph_node, find, for_each, max_element_with_comp, partition,
};
use crate::lib::array::array;
use crate::lib::iterator::{back_inserter, eq_wrap_iter, ne};
use crate::lib::optional::optional_3;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::eq;
use crate::lib::utility::pair;
use crate::src::base::bit_field::ArchOpcodeField;
use crate::src::base::hashing::hash;
use crate::src::base::iterator::reversed;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::backend::instruction::{
    ConstantOperand, Instruction, InstructionSequence, RpoNumber, UnallocatedOperand, print_arch_opcode,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, MemoryAccessMode};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::copies::lib::iterator::advance_schedule_graph_node;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneUnorderedMap, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::backend::instruction_codes::FlagsMode};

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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NumResources as u8 {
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
    pub unsafe fn construct(&self, resources: array<pair<ArchInstResource, i8>, 6>) {
        self.m().total_units = array::<i8, 6> { __elems: [0; 6] };
        self.m().free_units = array::<i8, 6> { __elems: [0; 6] };
        let begin = resources.begin_mut();
        let end = resources.end_mut();
        while !eq_wrap_iter(begin, end) {
            let pair { first: resource, second: units } = *begin.deref();
            self.set_units(resource, units);
            begin.inc();
        }
        self.reset();
    }

    #[inline]
    pub unsafe fn mark_issue(&self, resource: ArchInstResource) {
        let index = resource as i32;
        // DCHECK_GT(free_units[index], 0);
        let p = self.free_units.index_mut(index as usize);
        *p.m() = (*p).wrapping_sub(1);
    }

    #[inline]
    // DCHECK_GE(get_free_units(resource), 0);
    pub unsafe fn can_issue(&self, resource: ArchInstResource) -> bool { self.get_free_units(resource) != 0 }

    /// Get the number of free units of the given resource.
    #[inline]
    pub unsafe fn get_free_units(&self, resource: ArchInstResource) -> i8 { *self.free_units.index(resource as usize) }

    /// Reset the allocation table.
    #[inline]
    pub unsafe fn reset(&self) {
        for i in 0..ArchInstResource::NumResources as i32 {
            self.free_units(ArchInstResource::from_raw(i as u8));
        }
    }

    /// Set the maximum number of units for the given resource.
    #[inline]
    pub unsafe fn set_units(&self, resource: ArchInstResource, units: i8) {
        *self.total_units.index_mut(resource as usize).m() = units;
    }

    /// Set the number of free units to the maximum available.
    #[inline]
    pub unsafe fn free_units(&self, resource: ArchInstResource) {
        let total = self.get_total_units(resource);
        *self.free_units.index_mut(resource as usize).m() = total;
    }

    /// Get the total number of units of the given resource.
    #[inline]
    pub unsafe fn get_total_units(&self, resource: ArchInstResource) -> i8 {
        *self.total_units.index(resource as usize)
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
    pub zone: Ptr<Zone>,
    pub sequence: Ptr<InstructionSequence>,
    pub forward_sequence: SmallZoneVector<Ptr<Instruction>, 8>,
    pub backward_sequence: SmallZoneVector<Ptr<Instruction>, 8>,
    pub graph: ZoneVector<Ptr<ScheduleGraphNode>>,
    pub forward_ready_list: SchedulingQueue<{ SchedulingDirection::Forward as u8 }>,
    pub backward_ready_list: SchedulingQueue<{ SchedulingDirection::Backward as u8 }>,
    /// Last side effect instruction encountered while building the graph.
    pub last_side_effect_instr: Ptr<ScheduleGraphNode>,
    /// Set of load instructions encountered since the last side effect instruction
    /// which will be added as predecessors of the next instruction with side
    /// effects.
    pub pending_loads: ZoneVector<Ptr<ScheduleGraphNode>>,
    /// Last deoptimization or trap instruction encountered while building the
    /// graph.
    pub last_deopt_or_trap: Ptr<ScheduleGraphNode>,
    /// Keep track of definition points for virtual registers. This is used to
    /// record operand dependencies in the scheduling graph.
    pub operands_map: ZoneUnorderedMap<i32, Ptr<ScheduleGraphNode>, hash<i32>>,
}

impl InstructionScheduler {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.operands_map.destroy(); }
}

/// A scheduling graph node.
/// Represent an instruction and their dependencies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleGraphNode {
    pub instr: Ptr<Instruction>,
    pub successors: SmallZoneVector<Ptr<ScheduleGraphNode>, 8>,
    pub data_successors: SmallZoneVector<Ptr<ScheduleGraphNode>, 8>,
    pub predecessors: SmallZoneVector<Ptr<ScheduleGraphNode>, 8>,
    pub data_predecessors: SmallZoneVector<Ptr<ScheduleGraphNode>, 8>,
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
    pub unsafe fn has_unscheduled_predecessor(&self) -> bool { self.unscheduled_predecessors_count != 0 }

    /// Check if all the successors of this instruction have been scheduled.
    #[inline]
    pub unsafe fn has_unscheduled_successor(&self) -> bool { self.unscheduled_successor_count != 0 }

    /// Record that we have scheduled one of the predecessors of this node.
    #[inline]
    pub unsafe fn drop_unscheduled_predecessor(&self) {
        rt::dcheck!(0 < self.unscheduled_predecessors_count);
        self.m().unscheduled_predecessors_count = self.unscheduled_predecessors_count.wrapping_sub(1);
    }

    /// Record that we have scheduled one of the successors of this node.
    #[inline]
    pub unsafe fn drop_unscheduled_successor(&self) {
        rt::dcheck!(0 < self.unscheduled_successor_count);
        self.m().unscheduled_successor_count = self.unscheduled_successor_count.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn unscheduled_predecessors_count(&self) -> i32 { self.unscheduled_predecessors_count }

    #[inline]
    pub unsafe fn unscheduled_successor_count(&self) -> i32 { self.unscheduled_successor_count }

    #[inline]
    pub unsafe fn instruction(&self) -> Ptr<Instruction> { self.instr }

    #[inline]
    pub unsafe fn successors(&self) -> Ptr<SmallZoneVector<Ptr<Self>, 8>> { self.successors.p() }

    #[inline]
    pub unsafe fn data_successors(&self) -> Ptr<SmallZoneVector<Ptr<Self>, 8>> { self.data_successors.p() }

    #[inline]
    pub unsafe fn predecessors(&self) -> Ptr<SmallZoneVector<Ptr<Self>, 8>> { self.predecessors.p() }

    #[inline]
    pub unsafe fn data_predecessors(&self) -> Ptr<SmallZoneVector<Ptr<Self>, 8>> { self.data_predecessors.p() }

    #[inline]
    pub unsafe fn latency(&self) -> i32 { self.latency }

    #[inline]
    pub unsafe fn total_forward_latency(&self) -> i32 { self.total_forward_latency }

    #[inline]
    pub unsafe fn set_total_forward_latency(&self, latency: i32) { self.m().total_forward_latency = latency; }

    #[inline]
    pub unsafe fn total_backward_latency(&self) -> i32 { self.total_backward_latency }

    #[inline]
    pub unsafe fn set_total_backward_latency(&self, latency: i32) { self.m().total_backward_latency = latency; }

    #[inline]
    pub unsafe fn start_cycle(&self) -> i32 { self.start_cycle }

    #[inline]
    pub unsafe fn set_start_cycle(&self, start_cycle: i32) { self.m().start_cycle = start_cycle; }

    #[inline]
    pub unsafe fn resource(&self) -> ArchInstResource { self.resource }
}

/// Keep track of all nodes ready to be scheduled (i.e. all their dependencies
/// have been scheduled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulingQueue<const DIRECTION: u8> {
    pub ready: SmallZoneVector<Ptr<ScheduleGraphNode>, 8>,
    pub waiting: SmallZoneVector<Ptr<ScheduleGraphNode>, 16>,
    pub resource_table: ResourceAllocation,
    pub random_number_generator: optional_3<RandomNumberGenerator>,
}

impl<const DIRECTION: u8> SchedulingQueue<DIRECTION> {
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.is_waiting_empty() && self.is_ready_empty() }

    #[inline]
    pub unsafe fn is_ready_empty(&self) -> bool { self.ready.empty() }

    #[inline]
    pub unsafe fn is_waiting_empty(&self) -> bool { self.waiting.empty() }

    #[inline]
    pub unsafe fn can_issue(&self, resource: ArchInstResource) -> bool { self.resource_table().can_issue(resource) }

    #[inline]
    pub unsafe fn can_issue_schedule_graph_node(&self, node: Ptr<ScheduleGraphNode>) -> bool {
        self.resource_table().can_issue(node.resource())
    }

    #[inline]
    pub unsafe fn mark_issue(&self, resource: ArchInstResource) {
        self.resource_table().mark_issue(resource);
        self.resource_table().mark_issue(ArchInstResource::Fetch);
    }

    #[inline]
    pub unsafe fn resource_table(&self) -> Ptr<ResourceAllocation> { self.resource_table.p() }

    pub unsafe fn construct(&self, resource_table: ResourceAllocation, zone: Ptr<Zone>) {
        self.ready.construct::<{ INLINE_SIZE_8 }>(zone);
        self.waiting.construct::<{ INLINE_SIZE_16 }>(zone);
        self.m().resource_table = resource_table;
        self.m().random_number_generator = {
            let mut t = rt::room!(RandomNumberGenerator);
            t.construct_with_seed(V8_FLAGS.random_seed.to_value() as isize);
            optional_3::from_value_4(t.p())
        };
    }

    pub unsafe fn add_node(&self, node: Ptr<ScheduleGraphNode>) { self.waiting.push_back(node); }

    pub unsafe fn add_ready(&self, node: Ptr<ScheduleGraphNode>) { self.ready.push_back(node); }

    pub unsafe fn advance(&self, cycle: i32) {
        trace!(c"Advancing Cycle\n".p());
        let is_ready = move |n: Ptr<ScheduleGraphNode>| cycle >= n.start_cycle();
        let it = partition(self.waiting.begin_mut(), self.waiting.end_mut(), is_ready);
        self.ready.insert_pos(self.ready.end_mut(), self.waiting.begin_mut(), it);
        self.waiting.erase_with_erase_end(self.waiting.begin_mut(), it);
        self.resource_table().reset();
    }

    pub unsafe fn pop_best_candidate<const USE_TIE_BREAKER: u8>(&self, cycle: i32) -> Ptr<ScheduleGraphNode>
    where
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, USE_TIE_BREAKER>:
            CallWithValueAndValueAndValue,
    {
        // DCHECK(!is_empty());
        if self.ready.empty() {
            trace!(c"Ready queue empty\n".p());
            return Ptr::null();
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            {
                if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
                    printf(c"Ready instructions:\n".p(), rt::va!());
                }
            }
            for candidate in rt::each(self.ready.begin_mut(), self.ready.end_mut()) {
                if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
                    rt::object!(ss = stringstream::construct());
                    print_arch_opcode(
                        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        Ptr::to(&mut ArchOpcodeField::decode((*candidate).instruction().opcode())),
                    );
                    rt::object!(string, t = ss.str());
                    printf(c"- %s\n".p(), rt::va!(t.c_str()));
                }
            }
            self.resource_table().print_state();
        }
        if !self.can_issue(ArchInstResource::Fetch) {
            trace!(c"Can't fetch anymore\n".p());
            return Ptr::null();
        }
        // Filter the ready queue to only look at instructions for which we can issue.
        rt::object!(
            SmallVector<Ptr<ScheduleGraphNode>, 8>,
            issuable = <SmallVector<Ptr<ScheduleGraphNode>, 8>>::construct()
        );
        copy_if_schedule_graph_node(
            self.ready.begin_mut(),
            self.ready.end_mut(),
            back_inserter(issuable),
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2::<DIRECTION, USE_TIE_BREAKER> {
                this_: self.p(),
            },
        );
        if issuable.empty() {
            trace!(c"None of ready queue can issue.\n".p());
            return Ptr::null();
        }
        if V8_FLAGS.turbo_stress_instruction_scheduling.to_value() {
            // Pop a random node from the queue to perform stress tests on the
            // scheduler.
            let mut candidate = issuable.begin_mut();
            advance_schedule_graph_node(
                candidate.p(),
                self.random_number_generator.arrow_mut_2().next_int_with_max(issuable.size() as i32),
            );
            let result = *candidate;
            self.ready.erase(find::<_, _, *mut ScheduleGraphNode>(
                self.ready.begin_mut(),
                self.ready.end_mut(),
                result.p(),
            ));
            self.mark_issue(result.resource());
            return result;
        }
        // Prioritize the instruction with the highest latency on the path to reach
        // the end of the graph.
        let best_candidate = max_element_with_comp(
            issuable.begin_mut(),
            issuable.end_mut(),
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure::<DIRECTION, USE_TIE_BREAKER> {
                this_: self.p(),
            },
        );
        let result = *best_candidate;
        {
            if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
                printf(c"Selected:\n".p(), rt::va!());
            }
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            rt::object!(ss = stringstream::construct());
            print_arch_opcode(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut ArchOpcodeField::decode(result.instruction().opcode())),
            );
            rt::object!(string, t = ss.str());
            printf(c"- %s\n".p(), rt::va!(t.c_str()));
        }
        self.ready.erase(find::<_, _, *mut ScheduleGraphNode>(
            self.ready.begin_mut(),
            self.ready.end_mut(),
            result.p(),
        ));
        self.mark_issue(result.resource());
        result
    }
}

impl SchedulingQueue<{ SchedulingDirection::Backward as u8 }> {
    #[inline]
    pub unsafe fn get_total_latency_backward(&self, node: Ptr<ScheduleGraphNode>) -> i32 {
        node.total_backward_latency()
    }

    /// Use this heuristic when total latencies are the same.
    #[inline]
    pub unsafe fn get_tie_break_latency_backward(&self, node: Ptr<ScheduleGraphNode>) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = node.latency();
        // Accumulate the total latency of all the predecessors that are just
        // waiting for node to be scheduled.
        let range = node.data_predecessors();
        for predecessor in rt::values(range.begin(), range.end()) {
            if predecessor.unscheduled_successor_count() == 1 {
                latency = latency.wrapping_add(predecessor.total_backward_latency());
            }
        }
        latency as usize
    }
}

impl SchedulingQueue<{ SchedulingDirection::Forward as u8 }> {
    #[inline]
    pub unsafe fn get_total_latency_forward(&self, node: Ptr<ScheduleGraphNode>) -> i32 { node.total_forward_latency() }

    #[inline]
    pub unsafe fn get_tie_break_latency_forward(&self, node: Ptr<ScheduleGraphNode>) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = node.latency();
        // Accumulate the total latency of all the successors that are just
        // waiting for node to be scheduled.
        let range = node.data_successors();
        for successor in rt::values(range.begin(), range.end()) {
            if successor.unscheduled_predecessors_count() == 1 {
                latency = latency.wrapping_add(successor.total_forward_latency());
            }
        }
        latency as usize
    }
}

impl InstructionScheduler {
    #[inline]
    pub unsafe fn is_barrier(&self, flags: i32) -> bool { (flags & ArchOpcodeFlags::IsBarrier as i32) != 0 }

    /// Check whether the given instruction has side effects (e.g. function call,
    /// memory store).
    #[inline]
    pub unsafe fn has_side_effect(&self, flags: i32) -> bool { (flags & ArchOpcodeFlags::HasSideEffect as i32) != 0 }

    /// Return true if the instruction is a memory load.
    #[inline]
    pub unsafe fn is_load_operation(&self, flags: i32) -> bool {
        (flags & ArchOpcodeFlags::IsLoadOperation as i32) != 0
    }

    #[inline]
    pub unsafe fn can_trap(&self, instr: Ptr<Instruction>) -> bool {
        instr.is_trap()
            || instr.is_conditional_trap()
            || (instr.has_memory_access_mode()
                && !matches!(instr.memory_access_mode(), MemoryAccessMode::MemoryAccessDirect))
    }

    /// The scheduler will not move the following instructions before the last
    /// deopt/trap check:
    ///  * loads (this is conservative)
    ///  * instructions with side effect
    ///  * other deopts/traps
    /// Any other instruction can be moved, apart from those that raise exceptions
    /// on specific inputs - these are filtered out by the deopt/trap check.
    #[inline]
    pub unsafe fn may_need_deopt_or_trap_check(&self, instr: Ptr<Instruction>) -> bool {
        (self.get_instruction_flags(instr) & ArchOpcodeFlags::MayNeedDeoptOrTrapCheck as i32) != 0
    }

    /// Return true if the instruction cannot be moved before the last deopt or
    /// trap point we encountered.
    #[inline]
    pub unsafe fn depends_on_deopt_or_trap(&self, instr: Ptr<Instruction>, flags: i32) -> bool {
        self.may_need_deopt_or_trap_check(instr)
            || instr.is_deoptimize_call()
            || self.can_trap(instr)
            || self.has_side_effect(flags)
            || self.is_load_operation(flags)
    }

    /// Live-in register markers are nop instructions which are emitted at the
    /// beginning of a basic block so that the register allocator will find a
    /// defining instruction for live-in values. They must not be moved.
    /// Identify nops used as a definition point for live-in registers at
    /// function entry.
    #[inline]
    pub unsafe fn is_fixed_register_parameter(&self, instr: Ptr<Instruction>) -> bool {
        matches!(instr.arch_opcode(), ArchOpcode::ArchNop)
            && instr.output_count() == 1
            && instr.output_at(0).is_unallocated()
            && (UnallocatedOperand::cast(instr.output_at(0)).has_fixed_register_policy()
                || UnallocatedOperand::cast(instr.output_at(0)).has_fixed_fp_register_policy())
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn sequence(&self) -> Ptr<InstructionSequence> { self.sequence }

    #[inline]
    pub unsafe fn forward_sequence(&self) -> Ptr<SmallZoneVector<Ptr<Instruction>, 8>> { self.forward_sequence.p() }

    #[inline]
    pub unsafe fn backward_sequence(&self) -> Ptr<SmallZoneVector<Ptr<Instruction>, 8>> { self.backward_sequence.p() }
}

rt::forward!(SchedulingQueue<{ SchedulingDirection::Backward as u8 }> as GetTotalLatency: get_total_latency(&self, node: Ptr<ScheduleGraphNode>) -> i32 = Self::get_total_latency_backward);
rt::forward!(SchedulingQueue<{ SchedulingDirection::Forward as u8 }> as GetTotalLatency: get_total_latency(&self, node: Ptr<ScheduleGraphNode>) -> i32 = Self::get_total_latency_forward);
rt::forward!(SchedulingQueue<{ SchedulingDirection::Backward as u8 }> as GetTieBreakLatency: get_tie_break_latency(&self, node: Ptr<ScheduleGraphNode>) -> usize = Self::get_tie_break_latency_backward);
rt::forward!(SchedulingQueue<{ SchedulingDirection::Forward as u8 }> as GetTieBreakLatency: get_tie_break_latency(&self, node: Ptr<ScheduleGraphNode>) -> usize = Self::get_tie_break_latency_forward);

macro_rules! trace {
    ($a:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
}
pub(crate) use trace;

impl ResourceAllocation {
    pub unsafe fn print_state(&self) {
        trace!(c"Free Units:\n".p());
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- Fetch".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::Fetch) as i32));
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- IntSingle".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::IntSingle) as i32));
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- IntMulti".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::IntMulti) as i32));
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- FP".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::FP) as i32));
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- Load".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::Load) as i32));
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c"- Store".p(), rt::va!());
        }
        if V8_FLAGS.trace_turbo_instruction_scheduling.to_value() {
            printf(c": %d\n".p(), rt::va!(self.get_free_units(ArchInstResource::Store) as i32));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<const DIRECTION: u8, const USE_TIE_BREAKER: u8>
{
    pub this_: Ptr<SchedulingQueue<DIRECTION>>,
}

impl<const DIRECTION: u8, const USE_TIE_BREAKER: u8>
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<DIRECTION, USE_TIE_BREAKER>
{
    #[inline]
    pub unsafe fn call(&self, c: Ptr<ScheduleGraphNode>) -> bool { self.this_.can_issue_schedule_graph_node(c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerSchedulingQueuePopBestCandidateClosure<const DIRECTION: u8, const USE_TIE_BREAKER: u8> {
    pub this_: Ptr<SchedulingQueue<DIRECTION>>,
}

impl<const DIRECTION: u8>
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, { UseTieBreaker::Enable as u8 }>
{
    #[inline]
    pub unsafe fn call(&self, l: Ptr<ScheduleGraphNode>, r: Ptr<ScheduleGraphNode>) -> bool
    where
        SchedulingQueue<DIRECTION>: GetTotalLatency + GetTieBreakLatency,
    {
        if <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency(&self.this_, l)
            == <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency(&self.this_, r)
        {
            // Tie-breaking strategies.
            return <SchedulingQueue<DIRECTION> as GetTieBreakLatency>::get_tie_break_latency(&self.this_, l)
                < <SchedulingQueue<DIRECTION> as GetTieBreakLatency>::get_tie_break_latency(&self.this_, r);
        }
        <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency(&self.this_, l)
            < <SchedulingQueue<DIRECTION> as GetTotalLatency>::get_total_latency(&self.this_, r)
    }
}

impl
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<
        { SchedulingDirection::Forward as u8 },
        { UseTieBreaker::Disable as u8 },
    >
{
    #[inline]
    pub unsafe fn call_disable(&self, l: Ptr<ScheduleGraphNode>, r: Ptr<ScheduleGraphNode>) -> bool {
        self.this_.get_total_latency_forward(l) < self.this_.get_total_latency_forward(r)
    }
}

pub trait GetTotalLatency: Sized {
    unsafe fn get_total_latency(&self, node: Ptr<ScheduleGraphNode>) -> i32;
}

pub trait GetTieBreakLatency: Sized {
    unsafe fn get_tie_break_latency(&self, node: Ptr<ScheduleGraphNode>) -> usize;
}

impl<const DIRECTION: u8> CallWithValueAndValueAndValue
    for InstructionSchedulerSchedulingQueuePopBestCandidateClosure<DIRECTION, { UseTieBreaker::Enable as u8 }>
where
    SchedulingQueue<DIRECTION>: GetTotalLatency + GetTieBreakLatency,
{
    #[inline(always)]
    unsafe fn call(&self, l: Ptr<ScheduleGraphNode>, r: Ptr<ScheduleGraphNode>) -> bool {
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure::<DIRECTION, { UseTieBreaker::Enable as u8 }>::call(
            self, l, r,
        )
    }
}

rt::forward!(InstructionSchedulerSchedulingQueuePopBestCandidateClosure<{ SchedulingDirection::Forward as u8 }, { UseTieBreaker::Disable as u8 }> as CallWithValueAndValueAndValue: call(&self, l: Ptr<ScheduleGraphNode>, r: Ptr<ScheduleGraphNode>) -> bool = Self::call_disable);

impl ScheduleGraphNode {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, instr: Ptr<Instruction>, resource: ArchInstResource) {
        self.m().instr = instr;
        self.successors.construct::<{ INLINE_SIZE_8 }>(zone);
        self.data_successors.construct::<{ INLINE_SIZE_8 }>(zone);
        self.predecessors.construct::<{ INLINE_SIZE_8 }>(zone);
        self.data_predecessors.construct::<{ INLINE_SIZE_8 }>(zone);
        self.m().unscheduled_predecessors_count = 0;
        self.m().unscheduled_successor_count = 0;
        self.m().latency = InstructionScheduler::get_instruction_latency(instr);
        self.m().total_forward_latency = -1;
        self.m().total_backward_latency = -1;
        self.m().start_cycle = -1;
        self.m().resource = resource;
    }

    /// Mark the instruction represented by 'node' as a dependency of this one.
    /// The current instruction will be registered as an unscheduled predecessor
    /// of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn add_successor(&self, node: Ptr<Self>) {
        self.successors.push_back(node);
        node.m().unscheduled_predecessors_count = node.unscheduled_predecessors_count.wrapping_add(1);
    }

    /// Mark the current instruction as dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn add_predecessor(&self, node: Ptr<Self>) {
        self.predecessors.push_back(node);
        node.m().unscheduled_successor_count = node.unscheduled_successor_count.wrapping_add(1);
    }

    /// Mark the instruction represented by 'node' as a data-dependency of this
    /// one. The current instruction will be registered as an unscheduled
    /// predecessor of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn add_data_successor(&self, node: Ptr<Self>) {
        self.data_successors.push_back(node);
        self.add_successor(node);
    }

    /// Mark the current instruction as data-dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn add_data_predecessor(&self, node: Ptr<Self>) {
        self.data_predecessors.push_back(node);
        self.add_predecessor(node);
    }
}

impl InstructionScheduler {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, sequence: Ptr<InstructionSequence>) {
        self.m().zone = zone;
        self.m().sequence = sequence;
        self.forward_sequence.construct::<{ INLINE_SIZE_8 }>(zone);
        self.backward_sequence.construct::<{ INLINE_SIZE_8 }>(zone);
        self.m().graph = ZoneVector::<Ptr<ScheduleGraphNode>>::new(zone);
        self.forward_ready_list.construct(Self::get_resource_table(), zone);
        self.backward_ready_list.construct(Self::get_resource_table(), zone);
        self.m().last_side_effect_instr = Ptr::null();
        self.m().pending_loads = ZoneVector::<Ptr<ScheduleGraphNode>>::new(zone);
        self.m().last_deopt_or_trap = Ptr::null();
        self.operands_map.construct(zone, 0);
    }

    pub unsafe fn start_block(&self, rpo: RpoNumber) {
        // DCHECK(graph.empty());
        rt::dcheck!(self.last_side_effect_instr.is_null());
        // DCHECK(pending_loads.empty());
        rt::dcheck!(self.last_deopt_or_trap.is_null());
        // DCHECK(operands_map.empty());
        // DCHECK(forward_ready_list.is_empty());
        // DCHECK(backward_ready_list.is_empty());
        self.sequence().start_block(rpo);
    }

    pub unsafe fn end_block(&self, rpo: RpoNumber, terminator: Ptr<Instruction>) {
        self.schedule();
        self.sequence().end_block_with_terminator(rpo, terminator);
    }

    pub unsafe fn add_instruction(&self, instr: Ptr<Instruction>) {
        let flags = self.get_instruction_flags(instr);
        // Avoid adding barriers into the graph and just schedule instead. Do the
        // same for FixedRegisterParameter which are regalloc placeholders that can't
        // be moved.
        if self.is_barrier(flags) || self.is_fixed_register_parameter(instr) {
            self.schedule();
            self.sequence().add_instruction(instr);
            return;
        }
        let resource = Self::get_instruction_resource(instr);
        let new_node = self.zone().make_schedule_graph_node(self.zone(), instr, resource);
        // We should not have branches in the middle of a block.
        rt::dcheck!(!matches!(instr.flags_mode(), FlagsMode::Flags_branch));
        let add_dependence = |pred: Ptr<ScheduleGraphNode>, succ: Ptr<ScheduleGraphNode>| {
            pred.add_successor(succ);
            succ.add_predecessor(pred);
        };
        let add_data_dependence = |pred: Ptr<ScheduleGraphNode>, succ: Ptr<ScheduleGraphNode>| {
            pred.add_data_successor(succ);
            succ.add_data_predecessor(pred);
        };
        // Make sure that instructions are not scheduled before the last
        // deoptimization or trap point when they depend on it.
        if !self.last_deopt_or_trap.is_null() && self.depends_on_deopt_or_trap(instr, flags) {
            add_dependence(self.last_deopt_or_trap, new_node);
        }
        // Instructions with side effects and memory operations can't be
        // reordered with respect to each other.
        if self.has_side_effect(flags) {
            if !self.last_side_effect_instr.is_null() {
                add_dependence(self.last_side_effect_instr, new_node);
            }
            for load in rt::values(self.pending_loads.begin_mut(), self.pending_loads.end_mut()) {
                add_dependence(load, new_node);
            }
            self.pending_loads.clear();
            self.m().last_side_effect_instr = new_node;
        } else if self.is_load_operation(flags) {
            // Load operations can't be reordered with side effects instructions but
            // independent loads can be reordered with respect to each other.
            if !self.last_side_effect_instr.is_null() {
                add_dependence(self.last_side_effect_instr, new_node);
            }
            self.pending_loads.push_back_copy(new_node.p());
        } else if instr.is_deoptimize_call() || self.can_trap(instr) {
            // Ensure that deopts or traps are not reordered with respect to
            // side-effect instructions.
            if !self.last_side_effect_instr.is_null() {
                add_dependence(self.last_side_effect_instr, new_node);
            }
        }
        // Update last deoptimization or trap point.
        if instr.is_deoptimize_call() || self.can_trap(instr) {
            self.m().last_deopt_or_trap = new_node;
        }
        // Look for operand dependencies.
        let mut i: usize = 0;
        while i < instr.input_count() {
            let input = instr.input_at_mut(i);
            if input.is_unallocated() {
                let vreg = UnallocatedOperand::cast(input).virtual_register();
                let it = self.operands_map.find_mut_2(vreg.p());
                if !eq(it, self.operands_map.end_mut()) {
                    add_data_dependence(it.second, new_node);
                }
            }
            i += 1;
        }
        // Record the virtual registers defined by this instruction.
        let mut i: usize = 0;
        while i < instr.output_count() {
            let output = instr.output_at_mut(i);
            if output.is_unallocated() {
                *self.operands_map.index(Ptr::to(&mut UnallocatedOperand::cast(output).virtual_register())).m() =
                    new_node;
            } else if output.is_constant() {
                *self.operands_map.index(Ptr::to(&mut ConstantOperand::cast(output).virtual_register())).m() = new_node;
            }
            i += 1;
        }
        self.graph.push_back_copy(new_node.p());
    }

    /// Perform scheduling for the current block specifying the queue type to
    /// use to determine the next best candidate.
    pub unsafe fn schedule(&self) {
        trace!(c"Graph size: %zu\n".p(), self.graph.size());
        if self.graph.size() == 0 {
            return;
        }
        if self.graph.size() == 1 {
            self.sequence().add_instruction((*self.graph.index_mut(0)).instruction());
            self.reset();
            return;
        }
        // Compute total latencies so that we can schedule the critical path first.
        self.compute_total_latencies();
        let min_graph_size_for_backwards: usize = 4;
        if self.graph.size() >= min_graph_size_for_backwards
            && V8_FLAGS.experimental_turbo_instruction_scheduling.to_value()
        {
            let forward_cycles = self.schedule_forward::<{ UseTieBreaker::Enable as u8 }>();
            let backward_cycles = self.schedule_backward();
            if forward_cycles <= backward_cycles {
                trace!(c"Selecting forward, saves %d cycles.\n".p(), backward_cycles.wrapping_sub(forward_cycles));
                for_each(
                    self.forward_sequence().begin_mut(),
                    self.forward_sequence().end_mut(),
                    InstructionSchedulerScheduleClosure_2 { this_: self.p() },
                );
            } else {
                trace!(c"Selecting backward, saves %d cycles.\n".p(), forward_cycles.wrapping_sub(backward_cycles));
                for_each(
                    self.backward_sequence().rbegin(),
                    self.backward_sequence().rend(),
                    InstructionSchedulerScheduleClosure { this_: self.p() },
                );
            }
        } else {
            // Only perform forward scheduling, with the experimental flag governing
            // whether we use the tie-breaking heuristic.
            if V8_FLAGS.experimental_turbo_instruction_scheduling.to_value() {
                self.schedule_forward::<{ UseTieBreaker::Enable as u8 }>();
            } else {
                self.schedule_forward::<{ UseTieBreaker::Disable as u8 }>();
            }
            for_each(
                self.forward_sequence().begin_mut(),
                self.forward_sequence().end_mut(),
                InstructionSchedulerScheduleClosure_3 { this_: self.p() },
            );
        }
        self.reset();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure_2 {
    pub this_: Ptr<InstructionScheduler>,
}

impl InstructionSchedulerScheduleClosure_2 {
    #[inline]
    pub unsafe fn call(&self, inst: Ptr<Instruction>) { self.this_.sequence().add_instruction(inst); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure {
    pub this_: Ptr<InstructionScheduler>,
}

impl InstructionSchedulerScheduleClosure {
    #[inline]
    pub unsafe fn call(&self, inst: Ptr<Instruction>) { self.this_.sequence().add_instruction(inst); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerScheduleClosure_3 {
    pub this_: Ptr<InstructionScheduler>,
}

impl InstructionSchedulerScheduleClosure_3 {
    #[inline]
    pub unsafe fn call(&self, inst: Ptr<Instruction>) { self.this_.sequence().add_instruction(inst); }
}

impl InstructionScheduler {
    /// Reset own state.
    pub unsafe fn reset(&self) {
        self.graph.clear();
        self.operands_map.clear();
        self.pending_loads.clear();
        self.m().last_deopt_or_trap = Ptr::null();
        self.m().last_side_effect_instr = Ptr::null();
        self.forward_sequence.clear();
        self.backward_sequence.clear();
    }

    /// Perform forward scheduling for the current block.
    pub unsafe fn schedule_forward<const USE_TIE_BREAKER: u8>(&self) -> i32
    where
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<
            { SchedulingDirection::Forward as u8 },
            USE_TIE_BREAKER,
        >: CallWithValueAndValueAndValue,
    {
        trace!(c"Trying forward scheduling\n".p());
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(self.graph.begin_mut(), self.graph.end_mut()) {
            if !node.has_unscheduled_predecessor() {
                self.forward_ready_list.add_ready(node);
            }
        }
        // Go through the ready list and schedule the instructions.
        let mut cycle: i32 = 0;
        while !self.forward_ready_list.is_empty() {
            while !self.forward_ready_list.is_ready_empty() {
                trace!(c"Cycle: %d\n".p(), cycle);
                let candidate = self.forward_ready_list.pop_best_candidate::<USE_TIE_BREAKER>(cycle);
                if !candidate.is_null() {
                    self.forward_sequence().push_back(candidate.instruction());
                    let range = candidate.successors();
                    for successor in rt::values(range.begin_mut(), range.end_mut()) {
                        successor.drop_unscheduled_predecessor();
                        successor.set_start_cycle(successor.start_cycle().max(cycle.wrapping_add(candidate.latency())));
                        if !successor.has_unscheduled_predecessor() {
                            self.forward_ready_list.add_node(successor);
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            self.forward_ready_list.advance(cycle);
        }
        cycle
    }

    /// Perform backwardscheduling for the current block.
    pub unsafe fn schedule_backward(&self) -> i32 {
        // DCHECK(v8_flags.experimental_turbo_instruction_scheduling);
        trace!(c"Trying backward scheduling\n".p());
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(self.graph.begin_mut(), self.graph.end_mut()) {
            // Ensure we reset this after trying forward!
            node.set_start_cycle(-1);
            if !node.has_unscheduled_successor() {
                self.backward_ready_list.add_ready(node);
            }
        }
        let mut cycle: i32 = 0;
        while !self.backward_ready_list.is_empty() {
            while !self.backward_ready_list.is_ready_empty() {
                trace!(c"Cycle: %d\n".p(), cycle);
                let candidate = self.backward_ready_list.pop_best_candidate::<{ UseTieBreaker::Enable as u8 }>(cycle);
                if !candidate.is_null() {
                    self.backward_sequence().push_back(candidate.instruction());
                    let range = candidate.predecessors();
                    for predecessor in rt::values(range.begin_mut(), range.end_mut()) {
                        predecessor.drop_unscheduled_successor();
                        predecessor
                            .set_start_cycle(predecessor.start_cycle().max(cycle.wrapping_add(predecessor.latency())));
                        if !predecessor.has_unscheduled_successor() {
                            self.backward_ready_list.add_node(predecessor);
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            self.backward_ready_list.advance(cycle);
        }
        cycle
    }

    pub unsafe fn get_instruction_flags(&self, instr: Ptr<Instruction>) -> i32 {
        match instr.arch_opcode() {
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
            | ArchOpcode::X64Cmp32Any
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
            | ArchOpcode::X64I64x2ExtMulEvenI32x4S
            | ArchOpcode::X64I64x2ExtMulEvenI32x4U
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
            | ArchOpcode::X64Vpermq
            | ArchOpcode::X64I8x16Popcnt
            | ArchOpcode::X64Shufps
            | ArchOpcode::X64S32x4Rotate
            | ArchOpcode::X64S32x4Swizzle
            | ArchOpcode::X64S32x4Shuffle
            | ArchOpcode::X64Vpshufb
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
            | ArchOpcode::X64I64x4MulEvenI32x8S
            | ArchOpcode::X64I64x4MulEvenI32x8U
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
            | ArchOpcode::X64F32x8Round => self.get_target_instruction_flags(instr),
        }
    }

    pub unsafe fn compute_total_latencies(&self) {
        let range = reversed(self.graph.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let node = *begin.deref();
            let mut max_latency: i32 = 0;
            let range_2 = node.successors();
            for successor in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                rt::dcheck!(-1 != successor.total_forward_latency());
                if successor.total_forward_latency() > max_latency {
                    max_latency = successor.total_forward_latency();
                }
            }
            node.set_total_forward_latency(max_latency.wrapping_add(node.latency()));
            begin.inc();
        }
        // Only do backwards scheduling with the experimental feature.
        if V8_FLAGS.experimental_turbo_instruction_scheduling.to_value() {
            for node in rt::values(self.graph.begin_mut(), self.graph.end_mut()) {
                let mut max_latency: i32 = 0;
                let range_2 = node.predecessors();
                for predecessor in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                    rt::dcheck!(-1 != predecessor.total_backward_latency());
                    if predecessor.total_backward_latency() > max_latency {
                        max_latency = predecessor.total_backward_latency();
                    }
                }
                node.set_total_backward_latency(max_latency.wrapping_add(node.latency()));
            }
        }
    }
}
