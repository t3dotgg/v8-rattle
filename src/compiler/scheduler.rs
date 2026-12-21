// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/scheduler.cc, src/compiler/scheduler.h

use crate::lib::functional::less;
use crate::lib::iterator::ne;
use crate::lib::map::eq;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{shl, shl_3};
use crate::lib::utility::{pair, swap_mut};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check_eq, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::branch_hint_of;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::optional::ne_i32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    BasicBlockVector, NodeVector, ZoneDeque, ZoneMap, ZoneQueue, ZoneStack, ZoneVector,
};
use rt::{Place as _, Ptr, Text as _};

/// Computes a schedule from a graph, placing nodes into basic blocks and
/// ordering the basic blocks in the special RPO order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler {
    pub zone: Ptr<Zone>,
    pub graph: Ptr<TFGraph>,
    pub schedule: Ptr<Schedule>,
    pub flags: Flags<SchedulerFlag, u32>,
    /// Per-block list of nodes in reverse.
    pub scheduled_nodes: ZoneVector<Ptr<NodeVector>>,
    /// Fixed root nodes seed the worklist.
    pub schedule_root_nodes: NodeVector,
    /// Worklist of schedulable nodes.
    pub schedule_queue: ZoneQueue<Ptr<Node>>,
    /// Per-node data for all nodes.
    pub node_data: ZoneVector<SchedulerData>,
    /// Builds basic blocks for controls.
    pub control_flow_builder: Ptr<CFGBuilder>,
    /// Special RPO numbering of blocks.
    pub special_rpo: Ptr<SpecialRPONumberer>,
    /// Control dependence equivalence.
    pub equivalence: Ptr<ControlEquivalence>,
    pub tick_counter: Ptr<TickCounter>,
    pub profile_data: Ptr<ProfileDataFromFile>,
    pub common_dominator_cache: ZoneMap<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>,
}

impl Scheduler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.common_dominator_cache.destroy();
        self.schedule_queue.destroy::<64, 64>();
    }
}

/// Flags that control the mode of operation.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SchedulerFlag {
    NoFlags = 0,
    SplitNodes = 1 << 1,
    TempSchedule = 1 << 2,
}

/// Placement of a node changes during scheduling. The placement state
/// transitions over time while the scheduler is choosing a position:
///
///                   +---------------------+-----+----> Fixed
///                  /                     /     /
///    kUnknown ----+------> Coupled ----+     /
///                  \                         /
///                   +----> Schedulable ----+--------> Scheduled
///
/// 1) initialize_placement(): kUnknown -> Coupled|Schedulable|Fixed
/// 2) update_placement(): Coupled|Schedulable -> Fixed|Scheduled
///
/// We maintain the invariant that all nodes that are not reachable
/// from the end have kUnknown placement. After the prepare_uses phase runs,
/// also the opposite is true - all nodes with kUnknown placement are not
/// reachable from the end.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SchedulerPlacement {
    Unknown,
    Schedulable,
    Fixed,
    Coupled,
    Scheduled,
}

/// Per-node data tracked during scheduling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerData {
    /// Minimum legal RPO placement.
    pub minimum_block: Ptr<BasicBlock>,
    /// Number of unscheduled uses of this node.
    pub unscheduled_count: i32,
    /// Whether the node is fixed, schedulable,
    /// coupled to another node, or not yet known.
    pub placement: SchedulerPlacement,
}

impl Scheduler {
    #[inline]
    pub unsafe fn profile_data(&self) -> Ptr<ProfileDataFromFile> { self.profile_data }
}

impl rt::Destroy for Scheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scheduler) { Scheduler::destroy(&*this) }
}

macro_rules! trace {
    ($a:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_turbo_scheduler.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_turbo_scheduler.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        if crate::src::flags::flags::V8_FLAGS.trace_turbo_scheduler.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3, $a_4));
        }
    };
}
pub(crate) use trace;

impl Scheduler {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        graph: Ptr<TFGraph>,
        schedule: Ptr<Schedule>,
        flags: Flags<SchedulerFlag, u32>,
        node_count_hint: usize,
        tick_counter: Ptr<TickCounter>,
        profile_data: Ptr<ProfileDataFromFile>,
    ) {
        self.m().zone = zone;
        self.m().graph = graph;
        self.m().schedule = schedule;
        self.m().flags = flags;
        self.m().scheduled_nodes = ZoneVector::<Ptr<NodeVector>>::new(zone);
        self.m().schedule_root_nodes = NodeVector::new(zone);
        self.m().schedule_queue = ZoneQueue::<Ptr<Node>>::new(zone);
        self.m().node_data = ZoneVector::<SchedulerData>::new(zone);
        self.m().tick_counter = tick_counter;
        self.m().profile_data = profile_data;
        self.common_dominator_cache.construct(zone);
        self.node_data.reserve(node_count_hint);
        self.node_data.resize_with_value(graph.node_count(), Ptr::to(&mut self.default_scheduler_data()));
    }

    /// The complete scheduling algorithm. Creates a new schedule and places all
    /// nodes from the graph into it.
    pub unsafe fn compute_schedule(
        zone: Ptr<Zone>,
        graph: Ptr<TFGraph>,
        flags: Flags<SchedulerFlag, u32>,
        tick_counter: Ptr<TickCounter>,
        profile_data: Ptr<ProfileDataFromFile>,
    ) -> Ptr<Schedule> {
        let schedule_zone: Ptr<Zone> =
            if bitand_4(flags, SchedulerFlag::TempSchedule).to_mask_type() != 0 { zone } else { graph.zone() };
        // Reserve 10% more space for nodes if node splitting is enabled to try to
        // avoid resizing the vector since that would triple its zone memory usage.
        let node_hint_multiplier =
            if bitand_4(flags, SchedulerFlag::SplitNodes).to_mask_type() != 0 { 1.1f64 } else { 1.0f64 } as f32;
        let node_count_hint: usize = rt::f32_to_usize(node_hint_multiplier * graph.node_count() as f32);
        let schedule = schedule_zone.make_schedule(schedule_zone, node_count_hint);
        rt::object!(
            scheduler = Self::construct(zone, graph, schedule, flags, node_count_hint, tick_counter, profile_data)
        );
        scheduler.build_cfg();
        scheduler.compute_special_rpo_numbering();
        scheduler.generate_dominator_tree();
        scheduler.prepare_uses();
        scheduler.schedule_early();
        scheduler.schedule_late();
        scheduler.seal_final_schedule();
        schedule
    }

    #[inline]
    pub unsafe fn default_scheduler_data(&self) -> SchedulerData {
        let def = SchedulerData {
            minimum_block: self.schedule.start(),
            unscheduled_count: 0,
            placement: SchedulerPlacement::Unknown,
        };
        def
    }

    #[inline]
    pub unsafe fn get_data(&self, node: Ptr<Node>) -> Ptr<SchedulerData> {
        self.node_data.index_mut(node.id() as usize)
    }

    pub unsafe fn initialize_placement(&self, node: Ptr<Node>) -> SchedulerPlacement {
        let data = self.get_data(node);
        if matches!(data.placement, SchedulerPlacement::Fixed) {
            // Nothing to do for control nodes that have been already fixed in
            // the schedule.
            return data.placement;
        }
        rt::dcheck!(matches!(data.placement, SchedulerPlacement::Unknown));
        match node.opcode() {
            IrOpcodeValue::Parameter | IrOpcodeValue::OsrValue => {
                // Parameters and OSR values are always fixed to the start block.
                data.m().placement = SchedulerPlacement::Fixed;
            }
            IrOpcodeValue::Phi | IrOpcodeValue::EffectPhi => {
                // Phis and effect phis are fixed if their control inputs are, whereas
                // otherwise they are coupled to a floating control node.
                let p = self.get_placement(NodeProperties::get_control_input(node, 0));
                data.m().placement = if matches!(p, SchedulerPlacement::Fixed) {
                    SchedulerPlacement::Fixed
                } else {
                    SchedulerPlacement::Coupled
                };
            }
            _ => {
                // Control nodes that were not control-reachable from end may float.
                data.m().placement = SchedulerPlacement::Schedulable;
            }
        }
        data.placement
    }

    pub unsafe fn get_placement(&self, node: Ptr<Node>) -> SchedulerPlacement { self.get_data(node).placement }

    pub unsafe fn is_live(&self, node: Ptr<Node>) -> bool {
        !matches!(self.get_placement(node), SchedulerPlacement::Unknown)
    }

    pub unsafe fn update_placement(&self, node: Ptr<Node>, placement: SchedulerPlacement) {
        let data = self.get_data(node);
        if matches!(data.placement, SchedulerPlacement::Unknown) {
            // We only update control nodes from {Unknown} to {Fixed}.  Ideally, we
            // should check that {node} is a control node (including exceptional calls),
            // but that is expensive.
            rt::dcheck!(matches!(placement, SchedulerPlacement::Fixed));
            data.m().placement = placement;
            return;
        }
        match node.opcode() {
            IrOpcodeValue::Parameter => {
                // Parameters are fixed once and for all.
                unreachable!();
            }
            IrOpcodeValue::Phi | IrOpcodeValue::EffectPhi => {
                // Phis and effect phis are coupled to their respective blocks.
                rt::dcheck!(matches!(data.placement, SchedulerPlacement::Coupled));
                rt::dcheck!(matches!(placement, SchedulerPlacement::Fixed));
                let control = NodeProperties::get_control_input(node, 0);
                let block = self.schedule.block(control);
                self.schedule.add_node(block, node);
            }
            IrOpcodeValue::Start
            | IrOpcodeValue::Loop
            | IrOpcodeValue::Branch
            | IrOpcodeValue::Switch
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::IfException
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Merge
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::Assert
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless
            | IrOpcodeValue::Return
            | IrOpcodeValue::TailCall
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Throw
            | IrOpcodeValue::End => {
                // Control nodes force coupled uses to be placed.
                let range = node.uses();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if matches!(self.get_placement(use_), SchedulerPlacement::Coupled) {
                        rt::dcheck!(node == NodeProperties::get_control_input(use_, 0));
                        self.update_placement(use_, placement);
                    }
                    begin.inc();
                }
            }
            // DCHECK_EQ(Scheduler::Schedulable, data->placement);
            // DCHECK_EQ(Scheduler::Scheduled, placement);
            _ => {}
        }
        // Reduce the use count of the node's inputs to potentially make them
        // schedulable. If all the uses of a node have been scheduled, then the node
        // itself can be scheduled.
        let coupled_control_edge = self.get_coupled_control_edge(node);
        let range = node.input_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            rt::dcheck!(node == edge.from());
            if ne_i32(Ptr::to(&mut edge.index()), coupled_control_edge.p()) {
                self.decrement_unscheduled_use_count(edge.to(), node);
            }
            begin.inc();
        }
        data.m().placement = placement;
    }

    /// If the node is coupled, returns the coupled control edge index.
    #[inline]
    pub unsafe fn get_coupled_control_edge(&self, node: Ptr<Node>) -> optional_2<i32> {
        if matches!(self.get_placement(node), SchedulerPlacement::Coupled) {
            return optional_2::from_value(NodeProperties::first_control_index(node));
        }
        optional_2::new()
    }

    pub unsafe fn increment_unscheduled_use_count(&self, mut node: Ptr<Node>, from: Ptr<Node>) {
        // Tracking use counts for fixed nodes is useless.
        if matches!(self.get_placement(node), SchedulerPlacement::Fixed) {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if matches!(self.get_placement(node), SchedulerPlacement::Coupled) {
            node = NodeProperties::get_control_input(node, 0);
            rt::dcheck!(!matches!(self.get_placement(node), SchedulerPlacement::Fixed));
            rt::dcheck!(!matches!(self.get_placement(node), SchedulerPlacement::Coupled));
        }
        let p = self.get_data(node).unscheduled_count.p();
        *p.m() = (*p).wrapping_add(1);
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"  Use count of #%d:%s (used by #%d:%s)++ = %d\n".p(),
                    rt::va!(
                        node.id(),
                        node.op().mnemonic(),
                        from.id(),
                        from.op().mnemonic(),
                        self.get_data(node).unscheduled_count
                    ),
                );
            }
        }
    }

    pub unsafe fn decrement_unscheduled_use_count(&self, mut node: Ptr<Node>, from: Ptr<Node>) {
        // Tracking use counts for fixed nodes is useless.
        if matches!(self.get_placement(node), SchedulerPlacement::Fixed) {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if matches!(self.get_placement(node), SchedulerPlacement::Coupled) {
            node = NodeProperties::get_control_input(node, 0);
            rt::dcheck!(!matches!(self.get_placement(node), SchedulerPlacement::Fixed));
            rt::dcheck!(!matches!(self.get_placement(node), SchedulerPlacement::Coupled));
        }
        rt::dcheck!(0 < self.get_data(node).unscheduled_count);
        let p = self.get_data(node).unscheduled_count.p();
        *p.m() = (*p).wrapping_sub(1);
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"  Use count of #%d:%s (used by #%d:%s)-- = %d\n".p(),
                    rt::va!(
                        node.id(),
                        node.op().mnemonic(),
                        from.id(),
                        from.op().mnemonic(),
                        self.get_data(node).unscheduled_count
                    ),
                );
            }
        }
        if self.get_data(node).unscheduled_count == 0 {
            trace!(c"    newly eligible #%d:%s\n".p(), node.id(), node.op().mnemonic());
            self.schedule_queue.push_copy(node.p());
        }
    }
}

// -----------------------------------------------------------------------------
// Phase 1: Build control-flow graph.

/// Internal class to build a control flow graph (i.e the basic blocks and edges
/// between them within a Schedule) from the node graph. Visits control edges of
/// the graph backwards from an end node in order to find the connected control
/// subgraph, needed for scheduling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFGBuilder {
    pub zone: Ptr<Zone>,
    pub scheduler: Ptr<Scheduler>,
    pub schedule: Ptr<Schedule>,
    /// Mark indicating whether node is queued.
    pub queued: NodeMarker<bool>,
    /// Queue used for breadth-first traversal.
    pub queue: ZoneQueue<Ptr<Node>>,
    /// List of encountered control nodes.
    pub control: NodeVector,
    /// Component single-entry node.
    pub component_entry: Ptr<Node>,
    /// Component single-entry block.
    pub component_start: Ptr<BasicBlock>,
    /// Component single-exit block.
    pub component_end: Ptr<BasicBlock>,
}

impl CFGBuilder {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, scheduler: Ptr<Scheduler>) {
        self.m().zone = zone;
        self.m().scheduler = scheduler;
        self.m().schedule = scheduler.schedule;
        self.queued.construct(scheduler.graph, 2);
        self.m().queue = ZoneQueue::<Ptr<Node>>::new(zone);
        self.m().control = NodeVector::new(zone);
        self.m().component_entry = Ptr::null();
        self.m().component_start = Ptr::null();
        self.m().component_end = Ptr::null();
    }

    /// Run the control flow graph construction algorithm by walking the graph
    /// backwards from end through control edges, building and connecting the
    /// basic blocks for control nodes.
    #[inline]
    pub unsafe fn run(&self) {
        self.reset_data_structures();
        self.queue(self.scheduler.graph.end());
        while !self.queue.empty() {
            // Breadth-first backwards traversal.
            self.scheduler.tick_counter.tick_and_maybe_enter_safepoint();
            let node = *self.queue.front();
            self.queue.pop();
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                self.queue(node.input_at(i));
                i += 1;
            }
        }
        let mut i = self.control.begin_mut();
        while i != self.control.end_mut() {
            self.connect_blocks(*i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    /// Run the control flow graph construction for a minimal control-connected
    /// component ending in {exit} and merge that component into an existing
    /// control flow graph at the bottom of {block}.
    #[inline]
    pub unsafe fn run_with_block(&self, block: Ptr<BasicBlock>, exit: Ptr<Node>) {
        self.reset_data_structures();
        self.queue(exit);
        self.m().component_entry = Ptr::null();
        self.m().component_start = block;
        self.m().component_end = self.schedule.block(exit);
        self.scheduler.equivalence.run(exit);
        while !self.queue.empty() {
            // Breadth-first backwards traversal.
            self.scheduler.tick_counter.tick_and_maybe_enter_safepoint();
            let node = *self.queue.front();
            self.queue.pop();
            // Use control dependence equivalence to find a canonical single-entry
            // single-exit region that makes up a minimal component to be scheduled.
            if self.is_single_entry_single_exit_region(node, exit) {
                trace!(c"Found SESE at #%d:%s\n".p(), node.id(), node.op().mnemonic());
                rt::dcheck!(self.component_entry.is_null());
                self.m().component_entry = node;
                continue;
            }
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                self.queue(node.input_at(i));
                i += 1;
            }
        }
        rt::dcheck!(!self.component_entry.is_null());
        let mut i = self.control.begin_mut();
        while i != self.control.end_mut() {
            self.connect_blocks(*i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    #[inline]
    pub unsafe fn fix_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        self.schedule.add_node(block, node);
        self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
    }

    #[inline]
    pub unsafe fn queue(&self, node: Ptr<Node>) {
        // Mark the connected control nodes as they are queued.
        if !self.queued.get(node) {
            self.build_blocks(node);
            self.queue.push_copy(node.p());
            self.queued.set(node, true);
            self.control.push_back_copy(node.p());
        }
    }

    #[inline]
    pub unsafe fn build_blocks(&self, node: Ptr<Node>) {
        match node.opcode() {
            IrOpcodeValue::End => {
                self.fix_node(self.schedule.end(), node);
            }
            IrOpcodeValue::Start => {
                self.fix_node(self.schedule.start(), node);
            }
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => {
                self.build_block_for_node(node);
            }
            IrOpcodeValue::Terminate => {
                // Put Terminate in the loop to which it refers.
                let loop_ = NodeProperties::get_control_input(node, 0);
                let block = self.build_block_for_node(loop_);
                self.fix_node(block, node);
            }
            IrOpcodeValue::Branch | IrOpcodeValue::Switch => {
                self.build_blocks_for_successors(node);
            }
            // JS opcodes are just like calls => fall through.
            IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToNumber
            | IrOpcodeValue::JSToNumberConvertBigInt
            | IrOpcodeValue::JSToBigInt
            | IrOpcodeValue::JSToBigIntConvertNumber
            | IrOpcodeValue::JSToNumeric
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSStackCheck
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger
            | IrOpcodeValue::Call
            | IrOpcodeValue::FastApiCall
            | IrOpcodeValue::StringToLowerCaseIntl
            | IrOpcodeValue::StringToUpperCaseIntl
            | IrOpcodeValue::StringLocaleCompareIntl
            | IrOpcodeValue::LoadDictionaryField => {
                if NodeProperties::is_exceptional_call(node, Ptr::null()) {
                    self.build_blocks_for_successors(node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn connect_blocks(&self, node: Ptr<Node>) {
        match node.opcode() {
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => {
                self.connect_merge(node);
            }
            IrOpcodeValue::Branch => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_branch(node);
            }
            IrOpcodeValue::Switch => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_switch(node);
            }
            IrOpcodeValue::Deoptimize => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_deoptimize(node);
            }
            IrOpcodeValue::TailCall => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_tail_call(node);
            }
            IrOpcodeValue::Return => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_return(node);
            }
            IrOpcodeValue::Throw => {
                self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                self.connect_throw(node);
            }
            // JS opcodes are just like calls => fall through.
            IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToNumber
            | IrOpcodeValue::JSToNumberConvertBigInt
            | IrOpcodeValue::JSToBigInt
            | IrOpcodeValue::JSToBigIntConvertNumber
            | IrOpcodeValue::JSToNumeric
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSStackCheck
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger
            | IrOpcodeValue::Call
            | IrOpcodeValue::FastApiCall
            | IrOpcodeValue::StringToLowerCaseIntl
            | IrOpcodeValue::StringToUpperCaseIntl
            | IrOpcodeValue::StringLocaleCompareIntl
            | IrOpcodeValue::LoadDictionaryField => {
                if NodeProperties::is_exceptional_call(node, Ptr::null()) {
                    self.scheduler.update_placement(node, SchedulerPlacement::Fixed);
                    self.connect_call(node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn build_block_for_node(&self, node: Ptr<Node>) -> Ptr<BasicBlock> {
        let mut block = self.schedule.block(node);
        if block.is_null() {
            block = self.schedule.new_basic_block();
            trace!(c"Create block id:%d for #%d:%s\n".p(), block.id().to_int(), node.id(), node.op().mnemonic());
            self.fix_node(block, node);
        }
        block
    }

    #[inline]
    pub unsafe fn build_blocks_for_successors(&self, node: Ptr<Node>) {
        let successor_cnt = node.op().control_output_count() as usize;
        let successors = self.zone.allocate_array::<Ptr<Node>>(successor_cnt);
        NodeProperties::collect_control_projections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            self.build_block_for_node(*successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn collect_successor_blocks(
        &self,
        node: Ptr<Node>,
        successor_blocks: Ptr<Ptr<BasicBlock>>,
        successor_cnt: usize,
    ) {
        let successors = successor_blocks.cast::<Ptr<Node>>();
        NodeProperties::collect_control_projections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            *successor_blocks.add(index).m() = self.schedule.block(*successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn find_predecessor_block(&self, mut node: Ptr<Node>) -> Ptr<BasicBlock> {
        let mut predecessor_block: Ptr<BasicBlock> = Ptr::null();
        loop {
            predecessor_block = self.schedule.block(node);
            if !predecessor_block.is_null() {
                break;
            }
            node = NodeProperties::get_control_input(node, 0);
        }
        predecessor_block
    }

    #[inline]
    pub unsafe fn connect_call(&self, call: Ptr<Node>) {
        let mut successor_blocks = rt::room!([Ptr<BasicBlock>; 2]);
        self.collect_successor_blocks(call, successor_blocks.p().cast(), arraysize!(successor_blocks));
        // Consider the exception continuation to be deferred.
        successor_blocks[1].set_deferred(true);
        let call_control = NodeProperties::get_control_input(call, 0);
        let call_block = self.find_predecessor_block(call_control);
        self.trace_connect(call, call_block, successor_blocks[0]);
        self.trace_connect(call, call_block, successor_blocks[1]);
        self.schedule.add_call(call_block, call, successor_blocks[0], successor_blocks[1]);
    }

    #[inline]
    pub unsafe fn connect_branch(&self, branch: Ptr<Node>) {
        let mut successor_blocks = rt::room!([Ptr<BasicBlock>; 2]);
        self.collect_successor_blocks(branch, successor_blocks.p().cast(), arraysize!(successor_blocks));
        let mut hint_from_profile = BranchHint::None;
        let profile_data = self.scheduler.profile_data();
        if !profile_data.is_null() {
            hint_from_profile =
                profile_data.get_hint(successor_blocks[0].id().to_size(), successor_blocks[1].id().to_size());
        }
        // Consider branch hints.
        match hint_from_profile {
            BranchHint::None => match branch_hint_of(branch.op()) {
                BranchHint::None => {}
                BranchHint::True => {
                    successor_blocks[1].set_deferred(true);
                }
                BranchHint::False => {
                    successor_blocks[0].set_deferred(true);
                }
            },
            BranchHint::True => {
                successor_blocks[1].set_deferred(true);
            }
            BranchHint::False => {
                successor_blocks[0].set_deferred(true);
            }
        }
        if branch == self.component_entry {
            self.trace_connect(branch, self.component_start, successor_blocks[0]);
            self.trace_connect(branch, self.component_start, successor_blocks[1]);
            self.schedule.insert_branch(
                self.component_start,
                self.component_end,
                branch,
                successor_blocks[0],
                successor_blocks[1],
            );
        } else {
            let branch_control = NodeProperties::get_control_input(branch, 0);
            let branch_block = self.find_predecessor_block(branch_control);
            self.trace_connect(branch, branch_block, successor_blocks[0]);
            self.trace_connect(branch, branch_block, successor_blocks[1]);
            self.schedule.add_branch(branch_block, branch, successor_blocks[0], successor_blocks[1]);
        }
    }

    #[inline]
    pub unsafe fn connect_switch(&self, sw: Ptr<Node>) {
        let successor_count = sw.op().control_output_count() as usize;
        let successor_blocks = self.zone.allocate_array::<Ptr<BasicBlock>>(successor_count);
        self.collect_successor_blocks(sw, successor_blocks, successor_count);
        if sw == self.component_entry {
            for index in 0..successor_count {
                self.trace_connect(sw, self.component_start, *successor_blocks.add(index));
            }
            self.schedule.insert_switch(
                self.component_start,
                self.component_end,
                sw,
                successor_blocks,
                successor_count,
            );
        } else {
            let switch_control = NodeProperties::get_control_input(sw, 0);
            let switch_block = self.find_predecessor_block(switch_control);
            for index in 0..successor_count {
                self.trace_connect(sw, switch_block, *successor_blocks.add(index));
            }
            self.schedule.add_switch(switch_block, sw, successor_blocks, successor_count);
        }
        for index in 0..successor_count {
            if matches!(branch_hint_of((*(*successor_blocks.add(index)).front_mut()).op()), BranchHint::False) {
                (*successor_blocks.add(index)).set_deferred(true);
            }
        }
    }

    #[inline]
    pub unsafe fn connect_merge(&self, merge: Ptr<Node>) {
        // Don't connect the special merge at the end to its predecessors.
        if self.is_final_merge(merge) {
            return;
        }
        let block = self.schedule.block(merge);
        rt::dcheck!(!block.is_null());
        // For all of the merge's control inputs, add a goto at the end to the
        // merge's basic block.
        let range = merge.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let input = begin.deref();
            let predecessor_block = self.find_predecessor_block(input);
            self.trace_connect(merge, predecessor_block, block);
            self.schedule.add_goto(predecessor_block, block);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn connect_tail_call(&self, call: Ptr<Node>) {
        let call_control = NodeProperties::get_control_input(call, 0);
        let call_block = self.find_predecessor_block(call_control);
        self.trace_connect(call, call_block, Ptr::null());
        self.schedule.add_tail_call(call_block, call);
    }

    #[inline]
    pub unsafe fn connect_return(&self, ret_: Ptr<Node>) {
        let return_control = NodeProperties::get_control_input(ret_, 0);
        let return_block = self.find_predecessor_block(return_control);
        self.trace_connect(ret_, return_block, Ptr::null());
        self.schedule.add_return(return_block, ret_);
    }

    #[inline]
    pub unsafe fn connect_deoptimize(&self, deopt: Ptr<Node>) {
        let deoptimize_control = NodeProperties::get_control_input(deopt, 0);
        let deoptimize_block = self.find_predecessor_block(deoptimize_control);
        self.trace_connect(deopt, deoptimize_block, Ptr::null());
        self.schedule.add_deoptimize(deoptimize_block, deopt);
    }

    #[inline]
    pub unsafe fn connect_throw(&self, thr: Ptr<Node>) {
        let throw_control = NodeProperties::get_control_input(thr, 0);
        let throw_block = self.find_predecessor_block(throw_control);
        self.trace_connect(thr, throw_block, Ptr::null());
        self.schedule.add_throw(throw_block, thr);
    }

    #[inline]
    pub unsafe fn trace_connect(&self, node: Ptr<Node>, block: Ptr<BasicBlock>, succ: Ptr<BasicBlock>) {
        rt::dcheck!(!block.is_null());
        if succ.is_null() {
            trace!(c"Connect #%d:%s, id:%d -> end\n".p(), node.id(), node.op().mnemonic(), block.id().to_int());
        } else if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(
                c"Connect #%d:%s, id:%d -> id:%d\n".p(),
                rt::va!(node.id(), node.op().mnemonic(), block.id().to_int(), succ.id().to_int()),
            );
        }
    }

    #[inline]
    pub unsafe fn is_final_merge(&self, node: Ptr<Node>) -> bool {
        matches!(node.opcode(), IrOpcodeValue::Merge) && node == self.scheduler.graph.end().input_at(0)
    }

    #[inline]
    pub unsafe fn is_single_entry_single_exit_region(&self, entry: Ptr<Node>, exit: Ptr<Node>) -> bool {
        let entry_class = self.scheduler.equivalence.class_of(entry);
        let exit_class = self.scheduler.equivalence.class_of(exit);
        entry != exit && entry_class == exit_class
    }

    #[inline]
    pub unsafe fn reset_data_structures(&self) {
        self.control.clear();
        // DCHECK(queue.empty());
        // DCHECK(control.empty());
    }
}

impl Scheduler {
    pub unsafe fn build_cfg(&self) {
        trace!(c"--- CREATING CFG -------------------------------------------\n".p());
        // Instantiate a new control equivalence algorithm for the graph.
        self.m().equivalence = self.zone.make(ControlEquivalence::new(self.zone, self.graph));
        // Build a control-flow graph for the main control-connected component that
        // is being spanned by the graph's start and end nodes.
        self.m().control_flow_builder = self.zone.make_cfg_builder(self.zone, self.p());
        self.control_flow_builder.run();
        // Initialize per-block data.
        // Reserve an extra 10% to avoid resizing vector when fusing floating control.
        self.scheduled_nodes.reserve(rt::f64_to_usize(self.schedule.basic_block_count() as f64 * 1.1));
        self.scheduled_nodes.resize_usize(self.schedule.basic_block_count());
    }
}

// -----------------------------------------------------------------------------
// Phase 2: Compute special RPO and dominator tree.

/// Compute the special reverse-post-order block ordering, which is essentially
/// a RPO of the graph where loop bodies are contiguous. Properties:
/// 1. If block A is a predecessor of B, then A appears before B in the order,
///    unless B is a loop header and A is in the loop headed at B
///    (i.e. A -> B is a backedge).
/// => If block A dominates block B, then A appears before B in the order.
/// => If block A is a loop header, A appears before all blocks in the loop
///    headed at A.
/// 2. All loops are contiguous in the order (i.e. no intervening blocks that
///    do not belong to the loop.)
/// Note a simple RPO traversal satisfies (1) but not (2).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumberer {
    pub zone: Ptr<Zone>,
    pub schedule: Ptr<Schedule>,
    pub order: Ptr<BasicBlock>,
    pub beyond_end: Ptr<BasicBlock>,
    pub loops: ZoneVector<SpecialRPONumbererLoopInfo>,
    pub backedges: ZoneVector<pair<Ptr<BasicBlock>, usize>>,
    pub stack: ZoneVector<SpecialRPONumbererSpecialRPOStackFrame>,
    pub previous_block_count: usize,
    pub empty: BasicBlockVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumbererSpecialRPOStackFrame {
    pub block: Ptr<BasicBlock>,
    pub index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumbererLoopInfo {
    pub header: Ptr<BasicBlock>,
    pub outgoing: Ptr<BasicBlockVector>,
    pub members: Ptr<BitVector>,
    pub prev: Ptr<SpecialRPONumbererLoopInfo>,
    pub end: Ptr<BasicBlock>,
    pub start: Ptr<BasicBlock>,
}

impl SpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn add_outgoing(&self, zone: Ptr<Zone>, block: Ptr<BasicBlock>) {
        if self.outgoing.is_null() {
            self.m().outgoing = zone.make(BasicBlockVector::new(zone));
        }
        self.outgoing.push_back_copy(block.p());
    }
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, schedule: Ptr<Schedule>) {
        self.m().zone = zone;
        self.m().schedule = schedule;
        self.m().order = Ptr::null();
        self.m().beyond_end = Ptr::null();
        self.m().loops = ZoneVector::<SpecialRPONumbererLoopInfo>::new(zone);
        self.m().backedges = ZoneVector::<pair<Ptr<BasicBlock>, usize>>::new(zone);
        self.m().stack = ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::new(zone);
        self.m().previous_block_count = 0;
        self.m().empty = BasicBlockVector::with_size_usize_zone(0, zone);
    }

    /// Computes the special reverse-post-order for the main control flow graph,
    /// that is for the graph spanned between the schedule's start and end blocks.
    #[inline]
    pub unsafe fn compute_special_rpo(&self) {
        rt::dcheck!(0 == self.schedule.end().successor_count());
        rt::dcheck!(self.order.is_null()); // Main order does not exist yet.
        self.compute_and_insert_special_rpo(self.schedule.start(), self.schedule.end());
    }

    /// Computes the special reverse-post-order for a partial control flow graph,
    /// that is for the graph spanned between the given {entry} and {end} blocks,
    /// then updates the existing ordering with this new information.
    #[inline]
    pub unsafe fn update_special_rpo(&self, entry: Ptr<BasicBlock>, end: Ptr<BasicBlock>) {
        rt::dcheck!(!self.order.is_null()); // Main order to be updated is present.
        self.compute_and_insert_special_rpo(entry, end);
    }

    /// Serialize the previously computed order as a special reverse-post-order
    /// numbering for basic blocks into the final schedule.
    #[inline]
    pub unsafe fn serialize_rpo_into_schedule(&self) {
        let mut number: i32 = 0;
        let mut b = self.order;
        while !b.is_null() {
            b.set_rpo_number(number);
            number = number.wrapping_add(1);
            self.schedule.rpo_order_mut().push_back_copy(b.p());
            b = b.rpo_next();
        }
        self.beyond_end_sentinel().set_rpo_number(number);
    }

    #[inline]
    pub unsafe fn get_outgoing_blocks(&self, block: Ptr<BasicBlock>) -> Ptr<BasicBlockVector> {
        if Self::has_loop_number(block) {
            let loop_ = self.loops.index_mut(Self::get_loop_number(block) as usize);
            if !loop_.outgoing.is_null() {
                return loop_.outgoing;
            }
        }
        self.empty.p()
    }

    #[inline]
    pub unsafe fn has_loop_blocks(&self) -> bool { !self.loops.empty() }

    /// Numbering for BasicBlock::rpo_number for this block traversal:
    pub const BLOCK_ON_STACK: i32 = -2;

    pub const BLOCK_VISITED1: i32 = -3;

    pub const BLOCK_VISITED2: i32 = -4;

    pub const BLOCK_UNVISITED1: i32 = -1;

    pub const BLOCK_UNVISITED2: i32 = Self::BLOCK_VISITED1;

    #[inline]
    pub unsafe fn push(&self, depth: i32, child: Ptr<BasicBlock>, unvisited: i32) -> i32 {
        if child.rpo_number() == unvisited {
            self.stack.index_mut(depth as usize).m().block = child;
            self.stack.index_mut(depth as usize).m().index = 0;
            child.set_rpo_number(Self::BLOCK_ON_STACK);
            return depth.wrapping_add(1);
        }
        depth
    }

    #[inline]
    pub unsafe fn push_front(&self, head: Ptr<BasicBlock>, block: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        block.set_rpo_next(head);
        block
    }

    #[inline]
    pub unsafe fn get_loop_number(block: Ptr<BasicBlock>) -> i32 { block.loop_number() }

    #[inline]
    pub unsafe fn set_loop_number(block: Ptr<BasicBlock>, loop_number: i32) { block.set_loop_number(loop_number); }

    #[inline]
    pub unsafe fn has_loop_number(block: Ptr<BasicBlock>) -> bool { block.loop_number() >= 0 }

    /// We only need this special sentinel because some tests use the schedule's
    /// end block in actual control flow (e.g. with end having successors).
    #[inline]
    pub unsafe fn beyond_end_sentinel(&self) -> Ptr<BasicBlock> {
        if self.beyond_end.is_null() {
            let id = BasicBlockId::from_int(-1);
            self.m().beyond_end = self.schedule.zone().make_basic_block(self.schedule.zone(), id);
        }
        self.beyond_end
    }

    /// Compute special RPO for the control flow graph between {entry} and {end},
    /// mutating any existing order so that the result is still valid.
    #[inline]
    pub unsafe fn compute_and_insert_special_rpo(&self, entry: Ptr<BasicBlock>, end: Ptr<BasicBlock>) {
        // RPO should not have been serialized for this schedule yet.
        let _cmp = Self::BLOCK_UNVISITED1 == self.schedule.start().loop_number();
        rt::check!(_cmp, v8_fatal, c"kBlockUnvisited1 == schedule_->start()->loop_number()");
        let _cmp = Self::BLOCK_UNVISITED1 == self.schedule.start().rpo_number();
        rt::check!(_cmp, v8_fatal, c"kBlockUnvisited1 == schedule_->start()->rpo_number()");
        check_eq!(
            0,
            self.schedule.rpo_order_mut().size() as i32,
            c"0 == static_cast<int>(schedule_->rpo_order()->size())"
        );
        // Find correct insertion point within existing order.
        let insertion_point = entry.rpo_next();
        let mut order = insertion_point;
        // Perform an iterative RPO traversal using an explicit stack,
        // recording backedges that form cycles. O(|B|).
        rt::dcheck!(self.previous_block_count < self.schedule.basic_block_count());
        self.stack.resize_usize_2(self.schedule.basic_block_count().wrapping_sub(self.previous_block_count));
        self.m().previous_block_count = self.schedule.basic_block_count();
        let mut stack_depth = self.push(0, entry, Self::BLOCK_UNVISITED1);
        let mut num_loops = self.loops.size() as i32;
        while stack_depth > 0 {
            let current = stack_depth - 1;
            let frame = self.stack.index_mut(current as usize);
            if frame.block != end && frame.index < frame.block.successor_count() {
                // Process the next successor.
                let mut succ = frame.block.successor_at({
                    let v = frame.index;
                    frame.m().index = v.wrapping_add(1);
                    v
                });
                if succ.rpo_number() == Self::BLOCK_VISITED1 {
                    continue;
                }
                if succ.rpo_number() == Self::BLOCK_ON_STACK {
                    // The successor is on the stack, so this is a backedge (cycle).
                    self.backedges.push_back(Ptr::to(&mut pair::with_u1(frame.block, frame.index.wrapping_sub(1))));
                    if !Self::has_loop_number(succ) {
                        // Assign a new loop number to the header if it doesn't have one.
                        Self::set_loop_number(succ, num_loops);
                        num_loops = num_loops.wrapping_add(1);
                    }
                } else {
                    // Push the successor onto the stack.
                    rt::dcheck!(Self::BLOCK_UNVISITED1 == succ.rpo_number());
                    stack_depth = self.push(stack_depth, succ, Self::BLOCK_UNVISITED1);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = self.push_front(order, frame.block);
                frame.block.set_rpo_number(Self::BLOCK_VISITED1);
                stack_depth = stack_depth.wrapping_sub(1);
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops > self.loops.size() as i32 {
            // Otherwise, compute the loop information from the backedges in order
            // to perform a traversal that groups loop bodies together.
            self.compute_loop_info(self.stack.p(), num_loops as usize, self.backedges.p());
            // Initialize the "loop stack". Note the entry could be a loop header.
            let mut loop_: Ptr<SpecialRPONumbererLoopInfo> = if Self::has_loop_number(entry) {
                self.loops.index_mut(Self::get_loop_number(entry) as usize)
            } else {
                Ptr::null()
            };
            order = insertion_point;
            // Perform an iterative post-order traversal, visiting loop bodies before
            // edges that lead out of loops. Visits each block once, but linking loop
            // sections together is linear in the loop size, so overall is
            // O(|B| + max(loop_depth) * max(|loop|))
            stack_depth = self.push(0, entry, Self::BLOCK_UNVISITED2);
            while stack_depth > 0 {
                let frame = self.stack.index_mut((stack_depth - 1) as usize);
                let block = frame.block;
                let mut succ: Ptr<BasicBlock> = Ptr::null();
                if block != end && frame.index < block.successor_count() {
                    // Process the next normal successor.
                    succ = block.successor_at({
                        let v = frame.index;
                        frame.m().index = v.wrapping_add(1);
                        v
                    });
                } else if Self::has_loop_number(block) {
                    // Process additional outgoing edges from the loop header.
                    if block.rpo_number() == Self::BLOCK_ON_STACK {
                        // Finish the loop body the first time the header is left on the
                        // stack.
                        rt::dcheck!(!loop_.is_null() && loop_.header == block);
                        loop_.m().start = self.push_front(order, block);
                        order = loop_.end;
                        block.set_rpo_number(Self::BLOCK_VISITED2);
                        // Pop the loop stack and continue visiting outgoing edges within
                        // the context of the outer loop, if any.
                        loop_ = loop_.prev;
                        // We leave the loop header on the stack; the rest of this iteration
                        // and later iterations will go through its outgoing edges list.
                    }
                    // Use the next outgoing edge if there are any.
                    let outgoing_index = frame.index.wrapping_sub(block.successor_count());
                    let info = self.loops.index_mut(Self::get_loop_number(block) as usize);
                    rt::dcheck!(loop_ != info);
                    if block != entry && !info.outgoing.is_null() && outgoing_index < info.outgoing.size() {
                        succ = *info.outgoing.at_mut(outgoing_index);
                        frame.m().index = frame.index.wrapping_add(1);
                    }
                }
                if !succ.is_null() {
                    // Process the next successor.
                    if succ.rpo_number() == Self::BLOCK_ON_STACK {
                        continue;
                    }
                    if succ.rpo_number() == Self::BLOCK_VISITED2 {
                        continue;
                    }
                    rt::dcheck!(Self::BLOCK_UNVISITED2 == succ.rpo_number());
                    if !loop_.is_null() && !loop_.members.contains(succ.id().to_int()) {
                        // The successor is not in the current loop or any nested loop.
                        // Add it to the outgoing edges of this loop and visit it later.
                        loop_.add_outgoing(self.zone, succ);
                    } else {
                        // Push the successor onto the stack.
                        stack_depth = self.push(stack_depth, succ, Self::BLOCK_UNVISITED2);
                        if Self::has_loop_number(succ) {
                            // Push the inner loop onto the loop stack.
                            rt::dcheck!(Self::get_loop_number(succ) < num_loops);
                            let next = self.loops.index_mut(Self::get_loop_number(succ) as usize);
                            next.m().end = order;
                            next.m().prev = loop_;
                            loop_ = next;
                        }
                    }
                } else {
                    // Finished with all successors of the current block.
                    if Self::has_loop_number(block) {
                        // If we are going to pop a loop header, then add its entire body.
                        let info = self.loops.index_mut(Self::get_loop_number(block) as usize);
                        let mut b = info.start;
                        loop {
                            if b.rpo_next() == info.end {
                                b.set_rpo_next(order);
                                info.m().end = order;
                                break;
                            }
                            b = b.rpo_next();
                        }
                        order = info.start;
                    } else {
                        // Pop a single node off the stack and add it to the order.
                        order = self.push_front(order, block);
                        block.set_rpo_number(Self::BLOCK_VISITED2);
                    }
                    stack_depth = stack_depth.wrapping_sub(1);
                }
            }
        }
        // Publish new order the first time.
        if self.order.is_null() {
            self.m().order = order;
        }
        // Compute the correct loop headers and set the correct loop ends.
        let mut current_loop: Ptr<SpecialRPONumbererLoopInfo> = Ptr::null();
        let mut current_header = entry.loop_header();
        let mut loop_depth = entry.loop_depth();
        if entry.is_loop_header() {
            loop_depth = loop_depth.wrapping_sub(1); // Entry might be a loop header.
        }
        let mut b = order;
        while b != insertion_point {
            let current = b;
            // Reset BasicBlock::rpo_number again.
            current.set_rpo_number(Self::BLOCK_UNVISITED1);
            // Finish the previous loop(s) if we just exited them.
            while !current_header.is_null() && current == current_header.loop_end() {
                rt::dcheck!(current_header.is_loop_header());
                rt::dcheck!(!current_loop.is_null());
                current_loop = current_loop.prev;
                current_header = if current_loop.is_null() { Ptr::null() } else { current_loop.header };
                loop_depth = loop_depth.wrapping_sub(1);
            }
            current.set_loop_header(current_header);
            // Push a new loop onto the stack if this loop is a loop header.
            if Self::has_loop_number(current) {
                loop_depth = loop_depth.wrapping_add(1);
                current_loop = self.loops.index_mut(Self::get_loop_number(current) as usize);
                let loop_end = current_loop.end;
                current.set_loop_end(if loop_end.is_null() { self.beyond_end_sentinel() } else { loop_end });
                current_header = current_loop.header;
                trace!(c"id:%d is a loop header, increment loop depth to %d\n".p(), current.id().to_int(), loop_depth);
            }
            current.set_loop_depth(loop_depth);
            if current.loop_header().is_null() {
                trace!(c"id:%d is not in a loop (depth == %d)\n".p(), current.id().to_int(), current.loop_depth());
            } else if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"id:%d has loop header id:%d, (depth == %d)\n".p(),
                    rt::va!(current.id().to_int(), current.loop_header().id().to_int(), current.loop_depth()),
                );
            }
            b = b.rpo_next();
        }
    }

    /// Computes loop membership from the backedges of the control flow graph.
    #[inline]
    pub unsafe fn compute_loop_info(
        &self,
        queue: Ptr<ZoneVector<SpecialRPONumbererSpecialRPOStackFrame>>,
        num_loops: usize,
        backedges: Ptr<ZoneVector<pair<Ptr<BasicBlock>, usize>>>,
    ) {
        // Extend existing loop membership vectors.
        for loop_ in rt::each(self.loops.begin_mut(), self.loops.end_mut()) {
            loop_.members.resize(self.schedule.basic_block_count() as i32, self.zone);
        }
        // Extend loop information vector.
        self.loops.resize_with_value(num_loops, Ptr::to(&mut rt::zeroed!(SpecialRPONumbererLoopInfo)));
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * max(|loop|)
        let mut i: usize = 0;
        while i < backedges.size() {
            let member = backedges.at_mut(i).first;
            let header = member.successor_at(backedges.at_mut(i).second);
            let loop_num = Self::get_loop_number(header) as usize;
            if self.loops.index_mut(loop_num).header.is_null() {
                self.loops.index_mut(loop_num).m().header = header;
                self.loops.index_mut(loop_num).m().members =
                    self.zone.make_bit_vector(self.schedule.basic_block_count() as i32, self.zone);
            }
            let mut queue_length: i32 = 0;
            if member != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                if !self.loops.index_mut(loop_num).members.contains(member.id().to_int()) {
                    (*self.loops.index_mut(loop_num).members).add(member.id().to_int());
                }
                queue
                    .index_mut({
                        let v = queue_length;
                        queue_length = v.wrapping_add(1);
                        v
                    } as usize)
                    .m()
                    .block = member;
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while queue_length > 0 {
                queue_length -= 1;
                let block = queue.index_mut(queue_length as usize).block;
                let mut j: usize = 0;
                while j < block.predecessor_count() {
                    let pred = block.predecessor_at(j);
                    if pred != header {
                        if !self.loops.index_mut(loop_num).members.contains(pred.id().to_int()) {
                            (*self.loops.index_mut(loop_num).members).add(pred.id().to_int());
                            queue
                                .index_mut({
                                    let v = queue_length;
                                    queue_length = v.wrapping_add(1);
                                    v
                                } as usize)
                                .m()
                                .block = pred;
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
    }
}

impl Scheduler {
    /// Compute the RPO of blocks in an existing schedule.
    pub unsafe fn compute_special_rpo(zone: Ptr<Zone>, schedule: Ptr<Schedule>) -> Ptr<BasicBlockVector> {
        rt::local!(numberer = SpecialRPONumberer::construct(zone, schedule));
        numberer.compute_special_rpo();
        numberer.serialize_rpo_into_schedule();
        schedule.rpo_order_mut()
    }

    pub unsafe fn compute_special_rpo_numbering(&self) {
        trace!(c"--- COMPUTING SPECIAL RPO ----------------------------------\n".p());
        // Compute the special reverse-post-order for basic blocks.
        self.m().special_rpo = self.zone.make_special_rpo_numberer(self.zone, self.schedule);
        self.special_rpo.compute_special_rpo();
    }

    /// Returns the common dominator of {b1} and {b2} if it can be found in
    /// {common_dominator_cache}, or nullptr otherwise.
    /// Not meant to be called directly, only from {get_common_dominator}.
    pub unsafe fn get_common_dominator_if_cached(&self, b1: Ptr<BasicBlock>, b2: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        let entry1 = self.common_dominator_cache.find_mut(Ptr::to(&mut b1.id().to_int()));
        if eq(entry1, self.common_dominator_cache.end_mut()) {
            return Ptr::null();
        }
        let entry2 = entry1.second.find_mut(Ptr::to(&mut b2.id().to_int()));
        if eq(entry2, entry1.second.end_mut()) {
            return Ptr::null();
        }
        entry2.arrow().second
    }

    /// Uses {common_dominator_cache} to speed up repeated calls.
    pub unsafe fn get_common_dominator(&self, mut b1: Ptr<BasicBlock>, mut b2: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        // A very common fast case:
        if b1 == b2 {
            return b1;
        }
        // Try to find the common dominator by walking, if there is a chance of
        // finding it quickly.
        let cache_granularity: i32 = 63;
        let depth_difference = b1.dominator_depth().wrapping_sub(b2.dominator_depth());
        if depth_difference > -cache_granularity && depth_difference < cache_granularity {
            for _ in 0..cache_granularity {
                if b1.dominator_depth() < b2.dominator_depth() {
                    b2 = b2.dominator();
                } else {
                    b1 = b1.dominator();
                }
                if b1 == b2 {
                    return b1;
                }
            }
            // We might fall out of the loop here if the dominator tree has several
            // deep "parallel" subtrees.
        }
        // If it'd be a long walk, take the bus instead (i.e. use the cache).
        // To keep memory consumption low, there'll be a bus stop every 64 blocks.
        // First, walk to the nearest bus stop.
        if b1.dominator_depth() < b2.dominator_depth() {
            swap_mut(b1.p(), b2.p());
        }
        while (b1.dominator_depth() & cache_granularity) != 0 {
            if b1.dominator_depth() > b2.dominator_depth() {
                b1 = b1.dominator();
            } else {
                b2 = b2.dominator();
            }
            if b1 == b2 {
                return b1;
            }
        }
        // Then, walk from bus stop to bus stop until we either find a bus (i.e. an
        // existing cache entry) or the result. Make a list of any empty bus stops
        // we'd like to populate for next time.
        let max_new_cache_entries: i32 = 2 * 50; // Must be even.
        // This array stores a flattened list of pairs, e.g. if after finding the
        // {result}, we want to cache [(B11, B12) -> result, (B21, B22) -> result],
        // then we store [11, 12, 21, 22] here.
        rt::local!(new_cache_entries, [i32; 100]);
        // Next free slot in {new_cache_entries}.
        let mut new_cache_entries_cursor: i32 = 0;
        while b1 != b2 {
            if (b1.dominator_depth() & cache_granularity) == 0 {
                let maybe_cache_hit = self.get_common_dominator_if_cached(b1, b2);
                if !maybe_cache_hit.is_null() {
                    b2 = maybe_cache_hit;
                    b1 = b2;
                    break;
                } else if new_cache_entries_cursor < max_new_cache_entries {
                    let v = new_cache_entries_cursor;
                    new_cache_entries_cursor += 1;
                    *new_cache_entries.cast::<i32>().offset(v as isize).m() = b1.id().to_int();
                    let v_2 = new_cache_entries_cursor;
                    new_cache_entries_cursor = v_2.wrapping_add(1);
                    *new_cache_entries.cast::<i32>().offset(v_2 as isize).m() = b2.id().to_int();
                }
            }
            if b1.dominator_depth() > b2.dominator_depth() {
                b1 = b1.dominator();
            } else {
                b2 = b2.dominator();
            }
        }
        // Lastly, create new cache entries we noted down earlier.
        let result = b1;
        let mut i: i32 = 0;
        while i < new_cache_entries_cursor {
            let id1 = *new_cache_entries.cast::<i32>().offset(i as isize);
            i += 1;
            let id2 = *new_cache_entries.cast::<i32>().offset(i as isize);
            i = i.wrapping_add(1);
            let entry = self.common_dominator_cache.find_mut(id1.p());
            let mapping: Ptr<ZoneMap<i32, Ptr<BasicBlock>>>;
            if eq(entry, self.common_dominator_cache.end_mut()) {
                mapping = self.zone.make_zone_map::<i32, Ptr<BasicBlock>, less<i32>>(self.zone);
                *self.common_dominator_cache.index_copy(id1.p()).m() = mapping;
            } else {
                mapping = entry.second;
            }
            // If there was an existing entry, we would have found it earlier.
            // DCHECK_EQ(mapping->find(id2), mapping->end());
            mapping.insert_pair_2(Ptr::to(&mut pair::with_u1(id2, result)));
        }
        result
    }

    pub unsafe fn propagate_immediate_dominators(mut block: Ptr<BasicBlock>) {
        // nop
        while !block.is_null() {
            let mut pred = block.predecessors_mut().begin_mut();
            let end = block.predecessors_mut().end_mut();
            rt::dcheck!(pred != end); // All blocks except start have predecessors.
            let mut dominator = *pred;
            let mut deferred = dominator.deferred();
            // For multiple predecessors, walk up the dominator tree until a common
            // dominator is found. Visitation order guarantees that all predecessors
            // except for backwards edges have been visited.
            // We use a one-element cache for previously-seen dominators. This gets
            // hit a lot for functions that have long chains of diamonds, and in
            // those cases turns quadratic into linear complexity.
            let mut cache: Ptr<BasicBlock> = Ptr::null();
            pred = pred.add(1);
            while pred != end {
                'next: {
                    // Don't examine backwards edges.
                    if (*pred).dominator_depth() < 0 {
                        break 'next;
                    }
                    if (*pred).dominator_depth() > 3
                        && ((*pred).dominator().dominator() == cache
                            || (*pred).dominator().dominator().dominator() == cache)
                    {
                        // Nothing to do, the last iteration covered this case.
                        rt::dcheck!(dominator == BasicBlock::get_common_dominator(dominator, *pred));
                    } else {
                        dominator = BasicBlock::get_common_dominator(dominator, *pred);
                    }
                    cache = (*pred).dominator();
                    deferred = deferred & (*pred).deferred();
                }
                pred = pred.add(1);
            }
            block.set_dominator(dominator);
            block.set_dominator_depth(dominator.dominator_depth().wrapping_add(1));
            block.set_deferred(deferred | block.deferred());
            trace!(
                c"Block id:%d's idom is id:%d, depth = %d\n".p(),
                block.id().to_int(),
                dominator.id().to_int(),
                block.dominator_depth()
            );
            block = block.rpo_next();
        }
    }

    /// Computes the dominator tree on an existing schedule that has RPO computed.
    pub unsafe fn generate_dominator_tree_with_schedule(schedule: Ptr<Schedule>) {
        // Seed start block to be the first dominator.
        schedule.start().set_dominator_depth(0);
        // Build the block dominator tree resulting from the above seed.
        Self::propagate_immediate_dominators(schedule.start().rpo_next());
    }

    pub unsafe fn generate_dominator_tree(&self) {
        trace!(c"--- IMMEDIATE BLOCK DOMINATORS -----------------------------\n".p());
        Self::generate_dominator_tree_with_schedule(self.schedule);
    }
}

// -----------------------------------------------------------------------------
// Phase 3: Prepare use counts for nodes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareUsesVisitor {
    pub scheduler: Ptr<Scheduler>,
    pub schedule: Ptr<Schedule>,
    pub graph: Ptr<TFGraph>,
    pub visited: BitVector,
    pub stack: ZoneStack<Ptr<Node>>,
}

impl PrepareUsesVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { self.stack.destroy::<64, 64>(); }

    #[inline]
    pub unsafe fn construct(&self, scheduler: Ptr<Scheduler>, graph: Ptr<TFGraph>, zone: Ptr<Zone>) {
        self.m().scheduler = scheduler;
        self.m().schedule = scheduler.schedule;
        self.m().graph = graph;
        self.visited.construct_with_length(self.graph.node_count() as i32, zone);
        self.m().stack = ZoneStack::<Ptr<Node>>::new(zone);
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.initialize_placement(self.graph.end());
        while !self.stack.empty() {
            let node = *self.stack.top_mut();
            self.stack.pop::<64>();
            self.visit_inputs(node);
        }
    }

    #[inline]
    pub unsafe fn initialize_placement(&self, node: Ptr<Node>) {
        trace!(c"Pre #%d:%s\n".p(), node.id(), node.op().mnemonic());
        rt::dcheck!(!self.visited(node));
        if matches!(self.scheduler.initialize_placement(node), SchedulerPlacement::Fixed) {
            // Fixed nodes are always roots for schedule late.
            self.scheduler.schedule_root_nodes.push_back_copy(node.p());
            if !self.schedule.is_scheduled(node) {
                // Make sure root nodes are scheduled in their respective blocks.
                trace!(c"Scheduling fixed position node #%d:%s\n".p(), node.id(), node.op().mnemonic());
                let opcode = node.opcode();
                let block: Ptr<BasicBlock> = if matches!(opcode, IrOpcodeValue::Parameter) {
                    self.schedule.start()
                } else {
                    self.schedule.block(NodeProperties::get_control_input(node, 0))
                };
                rt::dcheck!(!block.is_null());
                self.schedule.add_node(block, node);
            }
        }
        self.stack.push_copy(node.p());
        self.visited.add(node.id() as i32);
    }

    #[inline]
    pub unsafe fn visit_inputs(&self, node: Ptr<Node>) {
        rt::dcheck!(!matches!(self.scheduler.get_placement(node), SchedulerPlacement::Unknown));
        let is_scheduled = self.schedule.is_scheduled(node);
        let coupled_control_edge = self.scheduler.get_coupled_control_edge(node);
        let range = node.input_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            let to = edge.to();
            rt::dcheck!(node == edge.from());
            if !self.visited(to) {
                self.initialize_placement(to);
            }
            if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"PostEdge #%d:%s->#%d:%s\n".p(),
                    rt::va!(node.id(), node.op().mnemonic(), to.id(), to.op().mnemonic()),
                );
            }
            rt::dcheck!(!matches!(self.scheduler.get_placement(to), SchedulerPlacement::Unknown));
            if !is_scheduled && ne_i32(Ptr::to(&mut edge.index()), coupled_control_edge.p()) {
                self.scheduler.increment_unscheduled_use_count(to, node);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn visited(&self, node: Ptr<Node>) -> bool { self.visited.contains(node.id() as i32) }
}

impl rt::Destroy for PrepareUsesVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareUsesVisitor) { PrepareUsesVisitor::destroy(&*this) }
}

impl Scheduler {
    pub unsafe fn prepare_uses(&self) {
        trace!(c"--- PREPARE USES -------------------------------------------\n".p());
        // Count the uses of every node, which is used to ensure that all of a
        // node's uses are scheduled before the node itself.
        rt::object!(prepare_uses = PrepareUsesVisitor::construct(self.p(), self.graph, self.zone));
        prepare_uses.run();
    }
}

// -----------------------------------------------------------------------------
// Phase 4: Schedule nodes early.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleEarlyNodeVisitor {
    pub scheduler: Ptr<Scheduler>,
    pub schedule: Ptr<Schedule>,
    pub queue: ZoneQueue<Ptr<Node>>,
}

impl ScheduleEarlyNodeVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { self.queue.destroy::<64, 64>(); }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, scheduler: Ptr<Scheduler>) -> Self {
        Self { scheduler, schedule: scheduler.schedule, queue: ZoneQueue::new(zone) }
    }

    /// Run the schedule early algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn run(&self, roots: Ptr<NodeVector>) {
        for root in rt::values(roots.begin_mut(), roots.end_mut()) {
            self.queue.push_copy(root.p());
        }
        while !self.queue.empty() {
            self.scheduler.tick_counter.tick_and_maybe_enter_safepoint();
            self.visit_node(*self.queue.front());
            self.queue.pop();
        }
    }

    /// Visits one node from the queue and propagates its current schedule early
    /// position to all uses. This in turn might push more nodes onto the queue.
    #[inline]
    pub unsafe fn visit_node(&self, node: Ptr<Node>) {
        let data = self.scheduler.get_data(node);
        // Fixed nodes already know their schedule early position.
        if matches!(self.scheduler.get_placement(node), SchedulerPlacement::Fixed) {
            data.m().minimum_block = self.schedule.block(node);
            if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"Fixing #%d:%s minimum_block = id:%d, dominator_depth = %d\n".p(),
                    rt::va!(
                        node.id(),
                        node.op().mnemonic(),
                        data.minimum_block.id().to_int(),
                        data.minimum_block.dominator_depth()
                    ),
                );
            }
        }
        // No need to propagate unconstrained schedule early positions.
        if data.minimum_block == self.schedule.start() {
            return;
        }
        // Propagate schedule early position.
        rt::dcheck!(!data.minimum_block.is_null());
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if self.scheduler.is_live(use_) {
                self.propagate_minimum_position_to_node(data.minimum_block, use_);
            }
            begin.inc();
        }
    }

    /// Propagates {block} as another minimum position into the given {node}. This
    /// has the net effect of computing the minimum dominator block of {node} that
    /// still post-dominates all inputs to {node} when the queue is processed.
    #[inline]
    pub unsafe fn propagate_minimum_position_to_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        let data = self.scheduler.get_data(node);
        // No need to propagate to fixed node, it's guaranteed to be a root.
        if matches!(self.scheduler.get_placement(node), SchedulerPlacement::Fixed) {
            return;
        }
        // Coupled nodes influence schedule early position of their control.
        if matches!(self.scheduler.get_placement(node), SchedulerPlacement::Coupled) {
            let control = NodeProperties::get_control_input(node, 0);
            self.propagate_minimum_position_to_node(block, control);
        }
        // Propagate new position if it is deeper down the dominator tree than the
        // current. Note that all inputs need to have minimum block position inside
        // the dominator chain of {node}'s minimum block position.
        // DCHECK(InsideSameDominatorChain(block, data->minimum_block));
        if block.dominator_depth() > data.minimum_block.dominator_depth() {
            data.m().minimum_block = block;
            self.queue.push_copy(node.p());
            if V8_FLAGS.trace_turbo_scheduler.to_value() {
                printf(
                    c"Propagating #%d:%s minimum_block = id:%d, dominator_depth = %d\n".p(),
                    rt::va!(
                        node.id(),
                        node.op().mnemonic(),
                        data.minimum_block.id().to_int(),
                        data.minimum_block.dominator_depth()
                    ),
                );
            }
        }
    }
}

impl rt::Destroy for ScheduleEarlyNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleEarlyNodeVisitor) { ScheduleEarlyNodeVisitor::destroy(&*this) }
}

impl Scheduler {
    pub unsafe fn schedule_early(&self) {
        if !self.special_rpo.has_loop_blocks() {
            trace!(c"--- NO LOOPS SO SKIPPING SCHEDULE EARLY --------------------\n".p());
            return;
        }
        trace!(c"--- SCHEDULE EARLY -----------------------------------------\n".p());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            trace!(c"roots: ".p());
            for node in rt::values(self.schedule_root_nodes.begin_mut(), self.schedule_root_nodes.end_mut()) {
                trace!(c"#%d:%s ".p(), node.id(), node.op().mnemonic());
            }
            trace!(c"\n".p());
        }
        // Compute the minimum block for each node thereby determining the earliest
        // position each node could be placed within a valid schedule.
        rt::scoped!(
            ScheduleEarlyNodeVisitor,
            schedule_early_visitor = ScheduleEarlyNodeVisitor::new(self.zone, self.p())
        );
        schedule_early_visitor.run(self.schedule_root_nodes.p());
    }
}

// -----------------------------------------------------------------------------
// Phase 5: Schedule nodes late.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleLateNodeVisitor {
    pub zone: Ptr<Zone>,
    pub scheduler: Ptr<Scheduler>,
    pub schedule: Ptr<Schedule>,
    pub marked: BitVector,
    pub marking_queue: ZoneDeque<Ptr<BasicBlock>>,
}

impl ScheduleLateNodeVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { self.marking_queue.destroy::<64, 64>(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, scheduler: Ptr<Scheduler>) {
        self.m().zone = zone;
        self.m().scheduler = scheduler;
        self.m().schedule = self.scheduler.schedule;
        self.marked.construct();
        self.m().marking_queue = ZoneDeque::<Ptr<BasicBlock>>::new(scheduler.zone);
    }

    /// Run the schedule late algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn run(&self, roots: Ptr<NodeVector>) {
        for root in rt::values(roots.begin_mut(), roots.end_mut()) {
            self.process_queue(root);
        }
    }

    #[inline]
    pub unsafe fn process_queue(&self, root: Ptr<Node>) {
        let queue = self.scheduler.schedule_queue.p();
        let range = root.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut node = begin.deref();
                // Don't schedule coupled nodes on their own.
                if matches!(self.scheduler.get_placement(node), SchedulerPlacement::Coupled) {
                    node = NodeProperties::get_control_input(node, 0);
                }
                // Test schedulability condition by looking at unscheduled use count.
                if self.scheduler.get_data(node).unscheduled_count != 0 {
                    break 'next;
                }
                queue.push_copy(node.p());
                loop {
                    self.scheduler.tick_counter.tick_and_maybe_enter_safepoint();
                    let n = *queue.front();
                    queue.pop();
                    self.visit_node(n);
                    if queue.empty() {
                        break;
                    }
                }
            }
            begin.inc();
        }
    }

    /// Visits one node from the queue of schedulable nodes and determines its
    /// schedule late position. Also hoists nodes out of loops to find a more
    /// optimal scheduling position.
    #[inline]
    pub unsafe fn visit_node(&self, node: Ptr<Node>) {
        rt::dcheck!(0 == self.scheduler.get_data(node).unscheduled_count);
        // Don't schedule nodes that are already scheduled.
        if self.schedule.is_scheduled(node) {
            return;
        }
        rt::dcheck!(matches!(self.scheduler.get_placement(node), SchedulerPlacement::Schedulable));
        // Determine the dominating block for all of the uses of this node. It is
        // the latest block that this node can be scheduled in.
        trace!(c"Scheduling #%d:%s\n".p(), node.id(), node.op().mnemonic());
        let mut block = self.get_common_dominator_of_uses(node);
        rt::dcheck!(!block.is_null());
        // The schedule early block dominates the schedule late block.
        let min_block = self.scheduler.get_data(node).minimum_block;
        rt::dcheck!(min_block == BasicBlock::get_common_dominator(block, min_block));
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(
                c"Schedule late of #%d:%s is id:%d at loop depth %d, minimum = id:%d\n".p(),
                rt::va!(
                    node.id(),
                    node.op().mnemonic(),
                    block.id().to_int(),
                    block.loop_depth(),
                    min_block.id().to_int()
                ),
            );
        }
        // Hoist nodes out of loops if possible. Nodes can be hoisted iteratively
        // into enclosing loop pre-headers until they would precede their schedule
        // early position.
        let mut hoist_block = self.get_hoist_block(block);
        if !hoist_block.is_null() && hoist_block.dominator_depth() >= min_block.dominator_depth() {
            rt::dcheck!(self.scheduler.special_rpo.has_loop_blocks());
            loop {
                trace!(
                    c"  hoisting #%d:%s to block id:%d\n".p(),
                    node.id(),
                    node.op().mnemonic(),
                    hoist_block.id().to_int()
                );
                rt::dcheck!(hoist_block.loop_depth() < block.loop_depth());
                block = hoist_block;
                hoist_block = self.get_hoist_block(hoist_block);
                if !(!hoist_block.is_null() && hoist_block.dominator_depth() >= min_block.dominator_depth()) {
                    break;
                }
            }
        } else if bitand_4(self.scheduler.flags, SchedulerFlag::SplitNodes).to_mask_type() != 0 {
            // Split the {node} if beneficial and return the new {block} for it.
            block = self.split_node(block, node);
        }
        // Schedule the node or a floating control structure.
        if IrOpcode::is_merge_opcode(node.opcode()) {
            self.schedule_floating_control(block, node);
        } else if matches!(node.opcode(), IrOpcodeValue::FinishRegion) {
            self.schedule_region(block, node);
        } else {
            self.schedule_node(block, node);
        }
    }

    #[inline]
    pub unsafe fn is_marked(&self, block: Ptr<BasicBlock>) -> bool { self.marked.contains(block.id().to_int()) }

    #[inline]
    pub unsafe fn mark(&self, block: Ptr<BasicBlock>) { self.marked.add(block.id().to_int()); }

    /// Mark {block} and push its non-marked predecessor on the marking queue.
    #[inline]
    pub unsafe fn mark_block(&self, block: Ptr<BasicBlock>) {
        self.mark(block);
        let range = block.predecessors_mut();
        for pred_block in rt::values(range.begin_mut(), range.end_mut()) {
            if self.is_marked(pred_block) {
                continue;
            }
            self.marking_queue.push_back_copy::<64>(pred_block.p());
        }
    }

    #[inline]
    pub unsafe fn split_node(&self, mut block: Ptr<BasicBlock>, node: Ptr<Node>) -> Ptr<BasicBlock> {
        // For now, we limit splitting to pure nodes.
        if !node.op().has_property(OperatorProperty::Pure) {
            return block;
        }
        // TODO(titzer): fix the special case of splitting of projections.
        if matches!(node.opcode(), IrOpcodeValue::Projection) {
            return block;
        }
        // The {block} is common dominator of all uses of {node}, so we cannot
        // split anything unless the {block} has at least two successors.
        rt::dcheck!(block == self.get_common_dominator_of_uses(node));
        if block.successor_count() < 2 {
            return block;
        }
        // Clear marking bits.
        // DCHECK(marking_queue.empty());
        self.marked.clear();
        let new_size = self.schedule.basic_block_count().wrapping_add(1) as i32;
        if self.marked.length() < new_size {
            self.marked.resize(new_size, self.scheduler.zone);
        }
        // Check if the {node} has uses in {block}.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !self.scheduler.is_live(edge.from()) {
                    break 'next;
                }
                let mut use_block = self.get_block_for_use(edge);
                if use_block.is_null() || self.is_marked(use_block) {
                    break 'next;
                }
                if use_block == block {
                    trace!(
                        c"  not splitting #%d:%s, it is used in id:%d\n".p(),
                        node.id(),
                        node.op().mnemonic(),
                        block.id().to_int()
                    );
                    self.marking_queue.clear::<64, 64>();
                    return block;
                }
                self.mark_block(use_block);
            }
            begin.inc();
        }
        // Compute transitive marking closure; a block is marked if all its
        // successors are marked.
        loop {
            'next: {
                let top_block = *self.marking_queue.front::<64>();
                self.marking_queue.pop_front::<64>();
                if self.is_marked(top_block) {
                    break 'next;
                }
                let mut marked = true;
                if top_block.loop_depth() == block.loop_depth() {
                    let range_2 = top_block.successors_mut();
                    for successor in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                        if !self.is_marked(successor) {
                            marked = false;
                            break;
                        }
                    }
                }
                if marked {
                    self.mark_block(top_block);
                }
            }
            if self.marking_queue.empty() {
                break;
            }
        }
        // If the (common dominator) {block} is marked, we know that all paths from
        // {block} to the end contain at least one use of {node}, and hence there's
        // no point in splitting the {node} in this case.
        if self.is_marked(block) {
            trace!(
                c"  not splitting #%d:%s, its common dominator id:%d is perfect\n".p(),
                node.id(),
                node.op().mnemonic(),
                block.id().to_int()
            );
            return block;
        }
        // Split {node} for uses according to the previously computed marking
        // closure. Every marking partition has a unique dominator, which get's a
        // copy of the {node} with the exception of the first partition, which get's
        // the {node} itself.
        rt::object!(
            dominators = ZoneMap::<Ptr<BasicBlock>, Ptr<Node>, less<Ptr<BasicBlock>>>::construct(self.scheduler.zone)
        );
        let range_2 = node.use_edges();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            'next: {
                let edge = begin_2.deref();
                if !self.scheduler.is_live(edge.from()) {
                    break 'next;
                }
                let mut use_block = self.get_block_for_use(edge);
                if use_block.is_null() {
                    break 'next;
                }
                while self.is_marked(use_block.dominator()) {
                    use_block = use_block.dominator();
                }
                let use_node = dominators.index_copy(use_block.p());
                if (*use_node).is_null() {
                    if dominators.size() == 1 {
                        // Place the {node} at {use_block}.
                        block = use_block;
                        *use_node.m() = node;
                        trace!(
                            c"  pushing #%d:%s down to id:%d\n".p(),
                            node.id(),
                            node.op().mnemonic(),
                            block.id().to_int()
                        );
                    } else {
                        // Place a copy of {node} at {use_block}.
                        *use_node.m() = self.clone_node(node);
                        trace!(
                            c"  cloning #%d:%s for id:%d\n".p(),
                            (*use_node).id(),
                            (*use_node).op().mnemonic(),
                            use_block.id().to_int()
                        );
                        self.scheduler.schedule_queue.push_copy(use_node);
                    }
                }
                edge.update_to(*use_node);
            }
            begin_2.inc();
        }
        block
    }

    #[inline]
    pub unsafe fn get_hoist_block(&self, block: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        if !self.scheduler.special_rpo.has_loop_blocks() {
            return Ptr::null();
        }
        if block.is_loop_header() {
            return block.dominator();
        }
        // We have to check to make sure that the {block} dominates all
        // of the outgoing blocks.  If it doesn't, then there is a path
        // out of the loop which does not execute this {block}, so we
        // can't hoist operations from this {block} out of the loop, as
        // that would introduce additional computations.
        let header_block = block.loop_header();
        if !header_block.is_null() {
            let range = self.scheduler.special_rpo.get_outgoing_blocks(header_block);
            for outgoing_block in rt::values(range.begin(), range.end()) {
                if self.scheduler.get_common_dominator(block, outgoing_block) != block {
                    return Ptr::null();
                }
            }
            return header_block.dominator();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn get_common_dominator_of_uses(&self, node: Ptr<Node>) -> Ptr<BasicBlock> {
        let mut block: Ptr<BasicBlock> = Ptr::null();
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !self.scheduler.is_live(edge.from()) {
                    break 'next;
                }
                let use_block = self.get_block_for_use(edge);
                block = if block.is_null() {
                    use_block
                } else if use_block.is_null() {
                    block
                } else {
                    self.scheduler.get_common_dominator(block, use_block)
                };
            }
            begin.inc();
        }
        block
    }

    #[inline]
    pub unsafe fn find_predecessor_block(&self, node: Ptr<Node>) -> Ptr<BasicBlock> {
        self.scheduler.control_flow_builder.find_predecessor_block(node)
    }

    #[inline]
    pub unsafe fn get_block_for_use(&self, edge: Edge) -> Ptr<BasicBlock> {
        // TODO(titzer): ignore uses from dead nodes (not visited in prepare_uses()).
        // Dead uses only occur if the graph is not trimmed before scheduling.
        let use_ = edge.from();
        if IrOpcode::is_phi_opcode(use_.opcode()) {
            // If the use is from a coupled (i.e. floating) phi, compute the common
            // dominator of its uses. This will not recurse more than one level.
            if matches!(self.scheduler.get_placement(use_), SchedulerPlacement::Coupled) {
                trace!(c"  inspecting uses of coupled #%d:%s\n".p(), use_.id(), use_.op().mnemonic());
                // TODO(titzer): reenable once above TODO is addressed.
                //        DCHECK_EQ(edge.to(), NodeProperties::get_control_input(use));
                return self.get_common_dominator_of_uses(use_);
            }
            // If the use is from a fixed (i.e. non-floating) phi, we use the
            // predecessor block of the corresponding control input to the merge.
            if matches!(self.scheduler.get_placement(use_), SchedulerPlacement::Fixed) {
                trace!(c"  input@%d into a fixed phi #%d:%s\n".p(), edge.index(), use_.id(), use_.op().mnemonic());
                let merge = NodeProperties::get_control_input(use_, 0);
                rt::dcheck!(IrOpcode::is_merge_opcode(merge.opcode()));
                let input = NodeProperties::get_control_input(merge, edge.index());
                return self.find_predecessor_block(input);
            }
        } else if IrOpcode::is_merge_opcode(use_.opcode()) {
            // If the use is from a fixed (i.e. non-floating) merge, we use the
            // predecessor block of the current input to the merge.
            if matches!(self.scheduler.get_placement(use_), SchedulerPlacement::Fixed) {
                trace!(c"  input@%d into a fixed merge #%d:%s\n".p(), edge.index(), use_.id(), use_.op().mnemonic());
                return self.find_predecessor_block(edge.to());
            }
        }
        let result = self.schedule.block(use_);
        if result.is_null() {
            return Ptr::null();
        }
        trace!(c"  must dominate use #%d:%s in id:%d\n".p(), use_.id(), use_.op().mnemonic(), result.id().to_int());
        result
    }

    #[inline]
    pub unsafe fn schedule_floating_control(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        self.scheduler.fuse_floating_control(block, node);
    }

    #[inline]
    pub unsafe fn schedule_region(&self, block: Ptr<BasicBlock>, region_end: Ptr<Node>) {
        // We only allow regions of instructions connected into a linear
        // effect chain. The only value allowed to be produced by a node
        // in the chain must be the value consumed by the finish_region node.

        // We schedule back to front; we first schedule finish_region.
        let _cmp = matches!(region_end.opcode(), IrOpcodeValue::FinishRegion);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kFinishRegion == region_end->opcode()");
        self.schedule_node(block, region_end);
        // Schedule the chain.
        let mut node = NodeProperties::get_effect_input(region_end, 0);
        while !matches!(node.opcode(), IrOpcodeValue::BeginRegion) {
            rt::dcheck!(0 == self.scheduler.get_data(node).unscheduled_count);
            rt::dcheck!(1 == node.op().effect_input_count());
            rt::dcheck!(1 == node.op().effect_output_count());
            rt::dcheck!(0 == node.op().control_output_count());
            // The value output (if there is any) must be consumed
            // by the EndRegion node.
            rt::dcheck!(node.op().value_output_count() == 0 || node == region_end.input_at(0));
            self.schedule_node(block, node);
            node = NodeProperties::get_effect_input(node, 0);
        }
        // Schedule the begin_region node.
        rt::dcheck!(0 == self.scheduler.get_data(node).unscheduled_count);
        self.schedule_node(block, node);
    }

    #[inline]
    pub unsafe fn schedule_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        self.schedule.plan_node(block, node);
        let block_id = block.id().to_size();
        if (*self.scheduler.scheduled_nodes.index_mut(block_id)).is_null() {
            *self.scheduler.scheduled_nodes.index_mut(block_id).m() = self.zone.make(NodeVector::new(self.zone));
        }
        (*self.scheduler.scheduled_nodes.index_mut(block_id)).push_back_copy(node.p());
        self.scheduler.update_placement(node, SchedulerPlacement::Scheduled);
    }

    #[inline]
    pub unsafe fn clone_node(&self, node: Ptr<Node>) -> Ptr<Node> {
        let input_count = node.input_count();
        let coupled_control_edge = self.scheduler.get_coupled_control_edge(node);
        let mut index: i32 = 0;
        while index < input_count {
            if ne_i32(index.p(), coupled_control_edge.p()) {
                let input = node.input_at(index);
                self.scheduler.increment_unscheduled_use_count(input, node);
            }
            index = index.wrapping_add(1);
        }
        let copy = self.scheduler.graph.clone_node(node);
        trace!(c"clone #%d:%s -> #%d\n".p(), node.id(), node.op().mnemonic(), copy.id());
        self.scheduler.node_data.resize_with_value(
            copy.id().wrapping_add(1) as usize,
            Ptr::to(&mut self.scheduler.default_scheduler_data()),
        );
        *self.scheduler.node_data.index_mut(copy.id() as usize).m() =
            *self.scheduler.node_data.index_mut(node.id() as usize);
        copy
    }
}

impl rt::Destroy for ScheduleLateNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleLateNodeVisitor) { ScheduleLateNodeVisitor::destroy(&*this) }
}

impl Scheduler {
    pub unsafe fn schedule_late(&self) {
        trace!(c"--- SCHEDULE LATE ------------------------------------------\n".p());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            trace!(c"roots: ".p());
            for node in rt::values(self.schedule_root_nodes.begin_mut(), self.schedule_root_nodes.end_mut()) {
                trace!(c"#%d:%s ".p(), node.id(), node.op().mnemonic());
            }
            trace!(c"\n".p());
        }
        // Schedule: Places nodes in dominator block of all their uses.
        rt::object!(schedule_late_visitor = ScheduleLateNodeVisitor::construct(self.zone, self.p()));
        schedule_late_visitor.run(self.schedule_root_nodes.p());
    }

    // -----------------------------------------------------------------------------
    // Phase 6: Seal the final schedule.

    /// Phase 6: Seal the final schedule.
    pub unsafe fn seal_final_schedule(&self) {
        trace!(c"--- SEAL FINAL SCHEDULE ------------------------------------\n".p());
        // Serialize the assembly order and reverse-post-order numbering.
        self.special_rpo.serialize_rpo_into_schedule();
        // Add collected nodes for basic blocks to their blocks in the right order.
        let mut block_num: i32 = 0;
        for nodes in rt::values(self.scheduled_nodes.begin_mut(), self.scheduled_nodes.end_mut()) {
            let id = BasicBlockId::from_int(block_num);
            block_num = block_num.wrapping_add(1);
            let block = self.schedule.get_block_by_id(id);
            if !nodes.is_null() {
                let range = reversed(nodes);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let node = *begin.deref();
                    self.schedule.add_node(block, node);
                    begin.inc();
                }
            }
        }
    }

    // -----------------------------------------------------------------------------

    pub unsafe fn fuse_floating_control(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        trace!(c"--- FUSE FLOATING CONTROL ----------------------------------\n".p());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(shl::<_, 38>(t, Ptr::new(rt::literal(b"Schedule before control flow fusion:\n\0"))), self.schedule);
        }
        // Iterate on phase 1: Build control-flow graph.
        self.control_flow_builder.run_with_block(block, node);
        // Iterate on phase 2: Compute special RPO and dominator tree.
        self.special_rpo.update_special_rpo(block, self.schedule.block(node));
        // TODO(turbofan): Currently "iterate on" means "re-run". Fix that.
        let mut b = block.rpo_next();
        while !b.is_null() {
            b.set_dominator_depth(-1);
            b.set_dominator(Ptr::null());
            b = b.rpo_next();
        }
        Self::propagate_immediate_dominators(block.rpo_next());
        // Iterate on phase 4: Schedule nodes early.
        // TODO(turbofan): The following loop gathering the propagation roots is a
        // temporary solution and should be merged into the rest of the scheduler as
        // soon as the approach settled for all floating loops.
        rt::local!(propagation_roots = NodeVector::construct_copy(self.control_flow_builder.control.p()));
        for control in
            rt::values(self.control_flow_builder.control.begin_mut(), self.control_flow_builder.control.end_mut())
        {
            let range = control.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) && self.is_live(use_) {
                    propagation_roots.push_back_copy(use_.p());
                }
                begin.inc();
            }
        }
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            trace!(c"propagation roots: ".p());
            for r in rt::values(propagation_roots.begin_mut(), propagation_roots.end_mut()) {
                trace!(c"#%d:%s ".p(), r.id(), r.op().mnemonic());
            }
            trace!(c"\n".p());
        }
        rt::scoped!(
            ScheduleEarlyNodeVisitor,
            schedule_early_visitor = ScheduleEarlyNodeVisitor::new(self.zone, self.p())
        );
        schedule_early_visitor.run(propagation_roots);
        // Move previously planned nodes.
        // TODO(turbofan): Improve that by supporting bulk moves.
        self.scheduled_nodes.resize_usize(self.schedule.basic_block_count());
        self.move_planned_nodes(block, self.schedule.block(node));
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(shl::<_, 37>(t, Ptr::new(rt::literal(b"Schedule after control flow fusion:\n\0"))), self.schedule);
        }
    }

    pub unsafe fn move_planned_nodes(&self, from: Ptr<BasicBlock>, to: Ptr<BasicBlock>) {
        trace!(c"Move planned nodes from id:%d to id:%d\n".p(), from.id().to_int(), to.id().to_int());
        let from_nodes = *self.scheduled_nodes.index_mut(from.id().to_size());
        let to_nodes = *self.scheduled_nodes.index_mut(to.id().to_size());
        if from_nodes.is_null() {
            return;
        }
        for node in rt::values(from_nodes.begin_mut(), from_nodes.end_mut()) {
            self.schedule.set_block_for_node(to, node);
        }
        if !to_nodes.is_null() {
            to_nodes.insert(to_nodes.end_mut(), from_nodes.begin_mut(), from_nodes.end_mut());
            from_nodes.clear();
        } else {
            swap_mut(
                self.scheduled_nodes.index_mut(from.id().to_size()),
                self.scheduled_nodes.index_mut(to.id().to_size()),
            );
        }
    }
}
