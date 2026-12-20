// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/scheduler.cc, src/compiler/scheduler.h

use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::lib::map::{MapBasicBlock, MapI32ZoneMapPtr, MapNodePtrBasicBlock, __map_iterator, eq};
use crate::lib::optional::optional;
use crate::lib::ostream::{shl, shl_4};
use crate::lib::queue::QueueNodePtrZoneDeque;
use crate::lib::stack::StackNode;
use crate::lib::tree::{TreeIteratorBasicBlock, TreeIteratorI32ZoneMapPtr, TreeNodeBasicBlock, __tree_node};
use crate::lib::utility::{PairI32ConstI32ZoneMapPtr, pair, swap_ref};
use crate::opaque::ValueTypeI32ZoneMapPtr;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check_eq, cmp_eq_impl_i32, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::branch_hint_of;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::node::{
    Edge, InputEdges, InputEdgesIterator, InputsConstIterator, Node, UseEdgesIterator, UsesConstIterator,
};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::copies::lib::optional::ne_i32;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneDeque, ZoneMap, ZoneMapI32ZoneMapPtr, ZoneMapNodePtrBasicBlock, ZoneQueue, ZoneStack, ZoneVector,
    ZoneVectorBasicBlock,
};

/// Computes a schedule from a graph, placing nodes into basic blocks and
/// ordering the basic blocks in the special RPO order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler {
    pub zone: *mut Zone,
    pub graph: *mut TFGraph,
    pub schedule: *mut Schedule,
    pub flags: Flags<SchedulerFlag, u32>,
    /// Per-block list of nodes in reverse.
    pub scheduled_nodes: ZoneVector<*mut ZoneVector<*mut Node>>,
    /// Fixed root nodes seed the worklist.
    pub schedule_root_nodes: ZoneVector<*mut Node>,
    /// Worklist of schedulable nodes.
    pub schedule_queue: ZoneQueue<*mut Node>,
    /// Per-node data for all nodes.
    pub node_data: ZoneVector<SchedulerData>,
    /// Builds basic blocks for controls.
    pub control_flow_builder: *mut CFGBuilder,
    /// Special RPO numbering of blocks.
    pub special_rpo: *mut SpecialRPONumberer,
    /// Control dependence equivalence.
    pub equivalence: *mut ControlEquivalence,
    pub tick_counter: *mut TickCounter,
    pub profile_data: *const ProfileDataFromFile,
    pub common_dominator_cache: ZoneMapI32ZoneMapPtr,
}

impl Scheduler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneMapI32ZoneMapPtr::destroy(&raw mut (*this).common_dominator_cache);
        ZoneQueue::<*mut Node>::destroy::<64, 64>(&raw mut (*this).schedule_queue);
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
    pub minimum_block: *mut BasicBlock,
    /// Number of unscheduled uses of this node.
    pub unscheduled_count: i32,
    /// Whether the node is fixed, schedulable,
    /// coupled to another node, or not yet known.
    pub placement: SchedulerPlacement,
}

impl Scheduler {
    #[inline]
    pub unsafe fn profile_data(this: *const Self) -> *const ProfileDataFromFile { (*this).profile_data }
}

impl rt::Destroy for Scheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scheduler) { Scheduler::destroy(this) }
}

macro_rules! trace {
    ($a:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3, $a_4));
        }
    };
}
pub(crate) use trace;

impl Scheduler {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        graph: *mut TFGraph,
        schedule: *mut Schedule,
        flags: Flags<SchedulerFlag, u32>,
        node_count_hint: usize,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) {
        (*this).zone = zone;
        (*this).graph = graph;
        (*this).schedule = schedule;
        (*this).flags = flags;
        (*this).scheduled_nodes = ZoneVector::<*mut ZoneVector<*mut Node>>::new(zone);
        (*this).schedule_root_nodes = ZoneVector::<*mut Node>::new(zone);
        (*this).schedule_queue = ZoneQueue::<*mut Node>::new(zone);
        (*this).node_data = ZoneVector::<SchedulerData>::new(zone);
        (*this).tick_counter = tick_counter;
        (*this).profile_data = profile_data;
        ZoneMapI32ZoneMapPtr::construct(&raw mut (*this).common_dominator_cache, zone);
        ZoneVector::<SchedulerData>::reserve(&raw mut (*this).node_data, node_count_hint);
        ZoneVector::<SchedulerData>::resize_with_value(
            &raw mut (*this).node_data,
            TFGraph::node_count(graph),
            &Self::default_scheduler_data(this),
        );
    }

    /// The complete scheduling algorithm. Creates a new schedule and places all
    /// nodes from the graph into it.
    pub unsafe fn compute_schedule(
        zone: *mut Zone,
        graph: *mut TFGraph,
        flags: Flags<SchedulerFlag, u32>,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) -> *mut Schedule {
        let schedule_zone: *mut Zone =
            if bitand_4::<SchedulerFlag, u32>(flags, SchedulerFlag::TempSchedule).to_u32() != 0 {
                zone
            } else {
                TFGraph::zone(graph)
            };
        // Reserve 10% more space for nodes if node splitting is enabled to try to
        // avoid resizing the vector since that would triple its zone memory usage.
        let node_hint_multiplier = if bitand_4::<SchedulerFlag, u32>(flags, SchedulerFlag::SplitNodes).to_u32() != 0 {
            1.1f64
        } else {
            1.0f64
        } as f32;
        let node_count_hint: usize = rt::f32_to_usize(node_hint_multiplier * TFGraph::node_count(graph) as f32);
        let schedule = Zone::make_schedule(schedule_zone, schedule_zone, node_count_hint);
        rt::object!(
            scheduler = Self::construct(zone, graph, schedule, flags, node_count_hint, tick_counter, profile_data)
        );
        Self::build_cfg(scheduler);
        Self::compute_special_rpo_numbering(scheduler);
        Self::generate_dominator_tree(scheduler);
        Self::prepare_uses(scheduler);
        Self::schedule_early(scheduler);
        Self::schedule_late(scheduler);
        Self::seal_final_schedule(scheduler);
        schedule
    }

    #[inline]
    pub unsafe fn default_scheduler_data(this: *mut Self) -> SchedulerData {
        let def = SchedulerData {
            minimum_block: Schedule::start((*this).schedule),
            unscheduled_count: 0,
            placement: SchedulerPlacement::Unknown,
        };
        def
    }

    #[inline]
    pub unsafe fn get_data(this: *mut Self, node: *mut Node) -> *mut SchedulerData {
        ZoneVector::<SchedulerData>::index(&raw mut (*this).node_data, Node::id(node) as usize)
    }

    pub unsafe fn initialize_placement(this: *mut Self, node: *mut Node) -> SchedulerPlacement {
        let data = Self::get_data(this, node);
        if matches!((*data).placement, SchedulerPlacement::Fixed) {
            // Nothing to do for control nodes that have been already fixed in
            // the schedule.
            return (*data).placement;
        }
        match Node::opcode(node) {
            IrOpcodeValue::Parameter | IrOpcodeValue::OsrValue => {
                // Parameters and OSR values are always fixed to the start block.
                (*data).placement = SchedulerPlacement::Fixed;
            }
            IrOpcodeValue::Phi | IrOpcodeValue::EffectPhi => {
                // Phis and effect phis are fixed if their control inputs are, whereas
                // otherwise they are coupled to a floating control node.
                let p = Self::get_placement(this, NodeProperties::get_control_input(node, 0));
                (*data).placement = if matches!(p, SchedulerPlacement::Fixed) {
                    SchedulerPlacement::Fixed
                } else {
                    SchedulerPlacement::Coupled
                };
            }
            _ => {
                // Control nodes that were not control-reachable from end may float.
                (*data).placement = SchedulerPlacement::Schedulable;
            }
        }
        (*data).placement
    }

    pub unsafe fn get_placement(this: *mut Self, node: *mut Node) -> SchedulerPlacement {
        (*Self::get_data(this, node)).placement
    }

    pub unsafe fn is_live(this: *mut Self, node: *mut Node) -> bool {
        !matches!(Self::get_placement(this, node), SchedulerPlacement::Unknown)
    }

    pub unsafe fn update_placement(this: *mut Self, node: *mut Node, placement: SchedulerPlacement) {
        let data = Self::get_data(this, node);
        if matches!((*data).placement, SchedulerPlacement::Unknown) {
            // We only update control nodes from {Unknown} to {Fixed}.  Ideally, we
            // should check that {node} is a control node (including exceptional calls),
            // but that is expensive.
            (*data).placement = placement;
            return;
        }
        match Node::opcode(node) {
            IrOpcodeValue::Parameter => {
                // Parameters are fixed once and for all.
                unreachable!();
            }
            IrOpcodeValue::Phi | IrOpcodeValue::EffectPhi => {
                // Phis and effect phis are coupled to their respective blocks.
                let control = NodeProperties::get_control_input(node, 0);
                let block = Schedule::block((*this).schedule, control);
                Schedule::add_node((*this).schedule, block, node);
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
                let range = Node::uses(node);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let use_ = begin.deref();
                    if matches!(Self::get_placement(this, use_), SchedulerPlacement::Coupled) {
                        Self::update_placement(this, use_, placement);
                    }
                    UsesConstIterator::inc(&raw mut begin);
                }
            }
            _ => {}
        }
        // Reduce the use count of the node's inputs to potentially make them
        // schedulable. If all the uses of a node have been scheduled, then the node
        // itself can be scheduled.
        let coupled_control_edge = Self::get_coupled_control_edge(this, node);
        let range = Node::input_edges(node);
        let mut begin = InputEdges::begin(&raw const range);
        let end = InputEdges::end(&raw const range);
        while begin.ne(end) {
            let edge = begin.deref();
            if ne_i32(&edge.index(), &raw const coupled_control_edge) {
                Self::decrement_unscheduled_use_count(this, edge.to(), node);
            }
            InputEdgesIterator::inc(&raw mut begin);
        }
        (*data).placement = placement;
    }

    /// If the node is coupled, returns the coupled control edge index.
    #[inline]
    pub unsafe fn get_coupled_control_edge(this: *mut Self, node: *mut Node) -> optional<i32> {
        if matches!(Self::get_placement(this, node), SchedulerPlacement::Coupled) {
            return optional::from_v(NodeProperties::first_control_index(node));
        }
        optional::<i32>::new_2()
    }

    pub unsafe fn increment_unscheduled_use_count(this: *mut Self, mut node: *mut Node, from: *mut Node) {
        // Tracking use counts for fixed nodes is useless.
        if matches!(Self::get_placement(this, node), SchedulerPlacement::Fixed) {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if matches!(Self::get_placement(this, node), SchedulerPlacement::Coupled) {
            node = NodeProperties::get_control_input(node, 0);
        }
        let p = &raw mut (*Self::get_data(this, node)).unscheduled_count;
        *p = (*p).wrapping_add(1);
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"  Use count of #%d:%s (used by #%d:%s)++ = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(from),
                        Operator::mnemonic(Node::op(from)),
                        (*Self::get_data(this, node)).unscheduled_count
                    ),
                );
            }
        }
    }

    pub unsafe fn decrement_unscheduled_use_count(this: *mut Self, mut node: *mut Node, from: *mut Node) {
        // Tracking use counts for fixed nodes is useless.
        if matches!(Self::get_placement(this, node), SchedulerPlacement::Fixed) {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if matches!(Self::get_placement(this, node), SchedulerPlacement::Coupled) {
            node = NodeProperties::get_control_input(node, 0);
        }
        let p = &raw mut (*Self::get_data(this, node)).unscheduled_count;
        *p = (*p).wrapping_sub(1);
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"  Use count of #%d:%s (used by #%d:%s)-- = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(from),
                        Operator::mnemonic(Node::op(from)),
                        (*Self::get_data(this, node)).unscheduled_count
                    ),
                );
            }
        }
        if (*Self::get_data(this, node)).unscheduled_count == 0 {
            trace!(c"    newly eligible #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            QueueNodePtrZoneDeque::push(&raw mut (*this).schedule_queue.base, &raw const node);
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
    pub zone: *mut Zone,
    pub scheduler: *mut Scheduler,
    pub schedule: *mut Schedule,
    /// Mark indicating whether node is queued.
    pub queued: NodeMarker<bool>,
    /// Queue used for breadth-first traversal.
    pub queue: ZoneQueue<*mut Node>,
    /// List of encountered control nodes.
    pub control: ZoneVector<*mut Node>,
    /// Component single-entry node.
    pub component_entry: *mut Node,
    /// Component single-entry block.
    pub component_start: *mut BasicBlock,
    /// Component single-exit block.
    pub component_end: *mut BasicBlock,
}

impl CFGBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone = zone;
        (*this).scheduler = scheduler;
        (*this).schedule = (*scheduler).schedule;
        NodeMarker::<bool>::construct(&raw mut (*this).queued, (*scheduler).graph, 2);
        (*this).queue = ZoneQueue::<*mut Node>::new(zone);
        (*this).control = ZoneVector::<*mut Node>::new(zone);
        (*this).component_entry = std::ptr::null_mut::<Node>();
        (*this).component_start = std::ptr::null_mut::<BasicBlock>();
        (*this).component_end = std::ptr::null_mut::<BasicBlock>();
    }

    /// Run the control flow graph construction algorithm by walking the graph
    /// backwards from end through control edges, building and connecting the
    /// basic blocks for control nodes.
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Self::reset_data_structures(this);
        Self::queue(this, TFGraph::end((*(*this).scheduler).graph));
        while !QueueNodePtrZoneDeque::empty_2(&raw const (*this).queue.base) {
            // Breadth-first backwards traversal.
            TickCounter::tick_and_maybe_enter_safepoint((*(*this).scheduler).tick_counter);
            let node = *QueueNodePtrZoneDeque::front_2(&raw mut (*this).queue.base);
            QueueNodePtrZoneDeque::pop::<64>(&raw mut (*this).queue.base);
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                Self::queue(this, Node::input_at(node, i));
                i += 1;
            }
        }
        let mut i = ZoneVector::<*mut Node>::begin(&raw mut (*this).control);
        while i != ZoneVector::<*mut Node>::end(&raw mut (*this).control) {
            Self::connect_blocks(this, *i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    /// Run the control flow graph construction for a minimal control-connected
    /// component ending in {exit} and merge that component into an existing
    /// control flow graph at the bottom of {block}.
    #[inline]
    pub unsafe fn run_with_block(this: *mut Self, block: *mut BasicBlock, exit: *mut Node) {
        Self::reset_data_structures(this);
        Self::queue(this, exit);
        (*this).component_entry = std::ptr::null_mut::<Node>();
        (*this).component_start = block;
        (*this).component_end = Schedule::block((*this).schedule, exit);
        ControlEquivalence::run((*(*this).scheduler).equivalence, exit);
        while !QueueNodePtrZoneDeque::empty_2(&raw const (*this).queue.base) {
            // Breadth-first backwards traversal.
            TickCounter::tick_and_maybe_enter_safepoint((*(*this).scheduler).tick_counter);
            let node = *QueueNodePtrZoneDeque::front_2(&raw mut (*this).queue.base);
            QueueNodePtrZoneDeque::pop::<64>(&raw mut (*this).queue.base);
            // Use control dependence equivalence to find a canonical single-entry
            // single-exit region that makes up a minimal component to be scheduled.
            if Self::is_single_entry_single_exit_region(this, node, exit) {
                trace!(c"Found SESE at #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
                (*this).component_entry = node;
                continue;
            }
            let max = NodeProperties::past_control_index(node);
            let mut i = NodeProperties::first_control_index(node);
            while i < max {
                Self::queue(this, Node::input_at(node, i));
                i += 1;
            }
        }
        let mut i = ZoneVector::<*mut Node>::begin(&raw mut (*this).control);
        while i != ZoneVector::<*mut Node>::end(&raw mut (*this).control) {
            Self::connect_blocks(this, *i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    #[inline]
    pub unsafe fn fix_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Schedule::add_node((*this).schedule, block, node);
        Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
    }

    #[inline]
    pub unsafe fn queue(this: *mut Self, node: *mut Node) {
        // Mark the connected control nodes as they are queued.
        if !NodeMarker::<bool>::get(&raw mut (*this).queued, node) {
            Self::build_blocks(this, node);
            QueueNodePtrZoneDeque::push(&raw mut (*this).queue.base, &raw const node);
            NodeMarker::<bool>::set(&raw mut (*this).queued, node, true);
            ZoneVector::<*mut Node>::push_back(&raw mut (*this).control, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn build_blocks(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcodeValue::End => {
                Self::fix_node(this, Schedule::end((*this).schedule), node);
            }
            IrOpcodeValue::Start => {
                Self::fix_node(this, Schedule::start((*this).schedule), node);
            }
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => {
                Self::build_block_for_node(this, node);
            }
            IrOpcodeValue::Terminate => {
                // Put Terminate in the loop to which it refers.
                let loop_ = NodeProperties::get_control_input(node, 0);
                let block = Self::build_block_for_node(this, loop_);
                Self::fix_node(this, block, node);
            }
            IrOpcodeValue::Branch | IrOpcodeValue::Switch => {
                Self::build_blocks_for_successors(this, node);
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
                if NodeProperties::is_exceptional_call(node, std::ptr::null_mut::<*mut Node>()) {
                    Self::build_blocks_for_successors(this, node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn connect_blocks(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcodeValue::Loop | IrOpcodeValue::Merge => {
                Self::connect_merge(this, node);
            }
            IrOpcodeValue::Branch => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_branch(this, node);
            }
            IrOpcodeValue::Switch => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_switch(this, node);
            }
            IrOpcodeValue::Deoptimize => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_deoptimize(this, node);
            }
            IrOpcodeValue::TailCall => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_tail_call(this, node);
            }
            IrOpcodeValue::Return => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_return(this, node);
            }
            IrOpcodeValue::Throw => {
                Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                Self::connect_throw(this, node);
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
                if NodeProperties::is_exceptional_call(node, std::ptr::null_mut::<*mut Node>()) {
                    Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Fixed);
                    Self::connect_call(this, node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn build_block_for_node(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        let mut block = Schedule::block((*this).schedule, node);
        if block.is_null() {
            block = Schedule::new_basic_block((*this).schedule);
            trace!(
                c"Create block id:%d for #%d:%s\n".as_ptr(),
                BasicBlock::id(block).to_int(),
                Node::id(node),
                Operator::mnemonic(Node::op(node))
            );
            Self::fix_node(this, block, node);
        }
        block
    }

    #[inline]
    pub unsafe fn build_blocks_for_successors(this: *mut Self, node: *mut Node) {
        let successor_cnt = Operator::control_output_count(Node::op(node)) as usize;
        let successors = Zone::allocate_array::<*mut Node>((*this).zone, successor_cnt);
        NodeProperties::collect_control_projections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            Self::build_block_for_node(this, *successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn collect_successor_blocks(
        this: *mut Self,
        node: *mut Node,
        successor_blocks: *mut *mut BasicBlock,
        successor_cnt: usize,
    ) {
        let successors = successor_blocks as *mut *mut Node;
        NodeProperties::collect_control_projections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            *successor_blocks.add(index) = Schedule::block((*this).schedule, *successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn find_predecessor_block(this: *mut Self, mut node: *mut Node) -> *mut BasicBlock {
        let mut predecessor_block: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
        loop {
            predecessor_block = Schedule::block((*this).schedule, node);
            if !predecessor_block.is_null() {
                break;
            }
            node = NodeProperties::get_control_input(node, 0);
        }
        predecessor_block
    }

    #[inline]
    pub unsafe fn connect_call(this: *mut Self, call: *mut Node) {
        let mut successor_blocks = rt::room!([*mut BasicBlock; 2]);
        Self::collect_successor_blocks(
            this,
            call,
            &raw mut successor_blocks as *mut *mut BasicBlock,
            arraysize!(successor_blocks),
        );
        // Consider the exception continuation to be deferred.
        BasicBlock::set_deferred(successor_blocks[1], true);
        let call_control = NodeProperties::get_control_input(call, 0);
        let call_block = Self::find_predecessor_block(this, call_control);
        Self::trace_connect(this, call, call_block, successor_blocks[0]);
        Self::trace_connect(this, call, call_block, successor_blocks[1]);
        Schedule::add_call((*this).schedule, call_block, call, successor_blocks[0], successor_blocks[1]);
    }

    #[inline]
    pub unsafe fn connect_branch(this: *mut Self, branch: *mut Node) {
        let mut successor_blocks = rt::room!([*mut BasicBlock; 2]);
        Self::collect_successor_blocks(
            this,
            branch,
            &raw mut successor_blocks as *mut *mut BasicBlock,
            arraysize!(successor_blocks),
        );
        let mut hint_from_profile = BranchHint::None;
        let profile_data = Scheduler::profile_data((*this).scheduler);
        if !profile_data.is_null() {
            hint_from_profile = ProfileDataFromFile::get_hint(
                profile_data,
                BasicBlock::id(successor_blocks[0]).to_size(),
                BasicBlock::id(successor_blocks[1]).to_size(),
            );
        }
        // Consider branch hints.
        match hint_from_profile {
            BranchHint::None => match branch_hint_of(Node::op(branch)) {
                BranchHint::None => {}
                BranchHint::True => {
                    BasicBlock::set_deferred(successor_blocks[1], true);
                }
                BranchHint::False => {
                    BasicBlock::set_deferred(successor_blocks[0], true);
                }
            },
            BranchHint::True => {
                BasicBlock::set_deferred(successor_blocks[1], true);
            }
            BranchHint::False => {
                BasicBlock::set_deferred(successor_blocks[0], true);
            }
        }
        if branch == (*this).component_entry {
            Self::trace_connect(this, branch, (*this).component_start, successor_blocks[0]);
            Self::trace_connect(this, branch, (*this).component_start, successor_blocks[1]);
            Schedule::insert_branch(
                (*this).schedule,
                (*this).component_start,
                (*this).component_end,
                branch,
                successor_blocks[0],
                successor_blocks[1],
            );
        } else {
            let branch_control = NodeProperties::get_control_input(branch, 0);
            let branch_block = Self::find_predecessor_block(this, branch_control);
            Self::trace_connect(this, branch, branch_block, successor_blocks[0]);
            Self::trace_connect(this, branch, branch_block, successor_blocks[1]);
            Schedule::add_branch((*this).schedule, branch_block, branch, successor_blocks[0], successor_blocks[1]);
        }
    }

    #[inline]
    pub unsafe fn connect_switch(this: *mut Self, sw: *mut Node) {
        let successor_count = Operator::control_output_count(Node::op(sw)) as usize;
        let successor_blocks = Zone::allocate_array::<*mut BasicBlock>((*this).zone, successor_count);
        Self::collect_successor_blocks(this, sw, successor_blocks, successor_count);
        if sw == (*this).component_entry {
            for index in 0..successor_count {
                Self::trace_connect(this, sw, (*this).component_start, *successor_blocks.add(index));
            }
            Schedule::insert_switch(
                (*this).schedule,
                (*this).component_start,
                (*this).component_end,
                sw,
                successor_blocks,
                successor_count,
            );
        } else {
            let switch_control = NodeProperties::get_control_input(sw, 0);
            let switch_block = Self::find_predecessor_block(this, switch_control);
            for index in 0..successor_count {
                Self::trace_connect(this, sw, switch_block, *successor_blocks.add(index));
            }
            Schedule::add_switch((*this).schedule, switch_block, sw, successor_blocks, successor_count);
        }
        for index in 0..successor_count {
            if matches!(branch_hint_of(Node::op(*BasicBlock::front(*successor_blocks.add(index)))), BranchHint::False) {
                BasicBlock::set_deferred(*successor_blocks.add(index), true);
            }
        }
    }

    #[inline]
    pub unsafe fn connect_merge(this: *mut Self, merge: *mut Node) {
        // Don't connect the special merge at the end to its predecessors.
        if Self::is_final_merge(this, merge) {
            return;
        }
        let block = Schedule::block((*this).schedule, merge);
        // For all of the merge's control inputs, add a goto at the end to the
        // merge's basic block.
        let range = Node::inputs(merge);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let input = begin.deref();
            let predecessor_block = Self::find_predecessor_block(this, input);
            Self::trace_connect(this, merge, predecessor_block, block);
            Schedule::add_goto((*this).schedule, predecessor_block, block);
            InputsConstIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn connect_tail_call(this: *mut Self, call: *mut Node) {
        let call_control = NodeProperties::get_control_input(call, 0);
        let call_block = Self::find_predecessor_block(this, call_control);
        Self::trace_connect(this, call, call_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::add_tail_call((*this).schedule, call_block, call);
    }

    #[inline]
    pub unsafe fn connect_return(this: *mut Self, ret_: *mut Node) {
        let return_control = NodeProperties::get_control_input(ret_, 0);
        let return_block = Self::find_predecessor_block(this, return_control);
        Self::trace_connect(this, ret_, return_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::add_return((*this).schedule, return_block, ret_);
    }

    #[inline]
    pub unsafe fn connect_deoptimize(this: *mut Self, deopt: *mut Node) {
        let deoptimize_control = NodeProperties::get_control_input(deopt, 0);
        let deoptimize_block = Self::find_predecessor_block(this, deoptimize_control);
        Self::trace_connect(this, deopt, deoptimize_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::add_deoptimize((*this).schedule, deoptimize_block, deopt);
    }

    #[inline]
    pub unsafe fn connect_throw(this: *mut Self, thr: *mut Node) {
        let throw_control = NodeProperties::get_control_input(thr, 0);
        let throw_block = Self::find_predecessor_block(this, throw_control);
        Self::trace_connect(this, thr, throw_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::add_throw((*this).schedule, throw_block, thr);
    }

    #[inline]
    pub unsafe fn trace_connect(this: *mut Self, node: *mut Node, block: *mut BasicBlock, succ: *mut BasicBlock) {
        if succ.is_null() {
            trace!(
                c"Connect #%d:%s, id:%d -> end\n".as_ptr(),
                Node::id(node),
                Operator::mnemonic(Node::op(node)),
                BasicBlock::id(block).to_int()
            );
        } else if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            print_f(
                c"Connect #%d:%s, id:%d -> id:%d\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::id(block).to_int(),
                    BasicBlock::id(succ).to_int()
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn is_final_merge(this: *mut Self, node: *mut Node) -> bool {
        matches!(Node::opcode(node), IrOpcodeValue::Merge)
            && node == Node::input_at(TFGraph::end((*(*this).scheduler).graph), 0)
    }

    #[inline]
    pub unsafe fn is_single_entry_single_exit_region(this: *const Self, entry: *mut Node, exit: *mut Node) -> bool {
        let entry_class = ControlEquivalence::class_of((*(*this).scheduler).equivalence, entry);
        let exit_class = ControlEquivalence::class_of((*(*this).scheduler).equivalence, exit);
        entry != exit && entry_class == exit_class
    }

    #[inline]
    pub unsafe fn reset_data_structures(this: *mut Self) { ZoneVector::<*mut Node>::clear(&raw mut (*this).control); }
}

impl Scheduler {
    pub unsafe fn build_cfg(this: *mut Self) {
        trace!(c"--- CREATING CFG -------------------------------------------\n".as_ptr());
        // Instantiate a new control equivalence algorithm for the graph.
        (*this).equivalence =
            Zone::make::<ControlEquivalence>((*this).zone, ControlEquivalence::new((*this).zone, (*this).graph));
        // Build a control-flow graph for the main control-connected component that
        // is being spanned by the graph's start and end nodes.
        (*this).control_flow_builder = Zone::make_cfg_builder((*this).zone, (*this).zone, this);
        CFGBuilder::run((*this).control_flow_builder);
        // Initialize per-block data.
        // Reserve an extra 10% to avoid resizing vector when fusing floating control.
        ZoneVector::<*mut ZoneVector<*mut Node>>::reserve(
            &raw mut (*this).scheduled_nodes,
            rt::f64_to_usize(Schedule::basic_block_count((*this).schedule) as f64 * 1.1),
        );
        ZoneVector::<*mut ZoneVector<*mut Node>>::resize(
            &raw mut (*this).scheduled_nodes,
            Schedule::basic_block_count((*this).schedule),
        );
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
    pub zone: *mut Zone,
    pub schedule: *mut Schedule,
    pub order: *mut BasicBlock,
    pub beyond_end: *mut BasicBlock,
    pub loops: ZoneVector<SpecialRPONumbererLoopInfo>,
    pub backedges: ZoneVectorBasicBlock,
    pub stack: ZoneVector<SpecialRPONumbererSpecialRPOStackFrame>,
    pub previous_block_count: usize,
    pub empty: ZoneVector<*mut BasicBlock>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumbererSpecialRPOStackFrame {
    pub block: *mut BasicBlock,
    pub index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumbererLoopInfo {
    pub header: *mut BasicBlock,
    pub outgoing: *mut ZoneVector<*mut BasicBlock>,
    pub members: *mut BitVector,
    pub prev: *mut SpecialRPONumbererLoopInfo,
    pub end: *mut BasicBlock,
    pub start: *mut BasicBlock,
}

impl SpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn add_outgoing(this: *mut Self, zone: *mut Zone, block: *mut BasicBlock) {
        if (*this).outgoing.is_null() {
            (*this).outgoing =
                Zone::make::<ZoneVector<*mut BasicBlock>>(zone, ZoneVector::<*mut BasicBlock>::new(zone));
        }
        ZoneVector::<*mut BasicBlock>::push_back((*this).outgoing, &raw const block);
    }
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, schedule: *mut Schedule) {
        (*this).zone = zone;
        (*this).schedule = schedule;
        (*this).order = std::ptr::null_mut::<BasicBlock>();
        (*this).beyond_end = std::ptr::null_mut::<BasicBlock>();
        (*this).loops = ZoneVector::<SpecialRPONumbererLoopInfo>::new(zone);
        (*this).backedges = ZoneVectorBasicBlock::new(zone);
        (*this).stack = ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::new(zone);
        (*this).previous_block_count = 0;
        (*this).empty = ZoneVector::<*mut BasicBlock>::with_size_usize_zone(0, zone);
    }

    /// Computes the special reverse-post-order for the main control flow graph,
    /// that is for the graph spanned between the schedule's start and end blocks.
    #[inline]
    pub unsafe fn compute_special_rpo(this: *mut Self) {
        Self::compute_and_insert_special_rpo(this, Schedule::start((*this).schedule), Schedule::end((*this).schedule));
    }

    /// Computes the special reverse-post-order for a partial control flow graph,
    /// that is for the graph spanned between the given {entry} and {end} blocks,
    /// then updates the existing ordering with this new information.
    #[inline]
    pub unsafe fn update_special_rpo(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        Self::compute_and_insert_special_rpo(this, entry, end);
    }

    /// Serialize the previously computed order as a special reverse-post-order
    /// numbering for basic blocks into the final schedule.
    #[inline]
    pub unsafe fn serialize_rpo_into_schedule(this: *mut Self) {
        let mut number: i32 = 0;
        let mut b = (*this).order;
        while !b.is_null() {
            BasicBlock::set_rpo_number(b, number);
            number = number.wrapping_add(1);
            ZoneVector::<*mut BasicBlock>::push_back(Schedule::rpo_order((*this).schedule), &raw const b);
            b = BasicBlock::rpo_next(b);
        }
        BasicBlock::set_rpo_number(Self::beyond_end_sentinel(this), number);
    }

    #[inline]
    pub unsafe fn get_outgoing_blocks(this: *mut Self, block: *mut BasicBlock) -> *const ZoneVector<*mut BasicBlock> {
        if Self::has_loop_number(block) {
            let loop_ = ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                &raw mut (*this).loops,
                Self::get_loop_number(block) as usize,
            ) as *const SpecialRPONumbererLoopInfo;
            if !(*loop_).outgoing.is_null() {
                return (*loop_).outgoing;
            }
        }
        &raw const (*this).empty
    }

    #[inline]
    pub unsafe fn has_loop_blocks(this: *const Self) -> bool {
        !ZoneVector::<SpecialRPONumbererLoopInfo>::empty(&raw const (*this).loops)
    }

    /// Numbering for BasicBlock::rpo_number for this block traversal:
    pub const BLOCK_ON_STACK: i32 = -2;

    pub const BLOCK_VISITED1: i32 = -3;

    pub const BLOCK_VISITED2: i32 = -4;

    pub const BLOCK_UNVISITED1: i32 = -1;

    pub const BLOCK_UNVISITED2: i32 = Self::BLOCK_VISITED1;

    #[inline]
    pub unsafe fn push(this: *mut Self, depth: i32, child: *mut BasicBlock, unvisited: i32) -> i32 {
        if BasicBlock::rpo_number(child) == unvisited {
            (*ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(&raw mut (*this).stack, depth as usize))
                .block = child;
            (*ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(&raw mut (*this).stack, depth as usize))
                .index = 0;
            BasicBlock::set_rpo_number(child, Self::BLOCK_ON_STACK);
            return depth.wrapping_add(1);
        }
        depth
    }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, head: *mut BasicBlock, block: *mut BasicBlock) -> *mut BasicBlock {
        BasicBlock::set_rpo_next(block, head);
        block
    }

    #[inline]
    pub unsafe fn get_loop_number(block: *mut BasicBlock) -> i32 { BasicBlock::loop_number(block) }

    #[inline]
    pub unsafe fn set_loop_number(block: *mut BasicBlock, loop_number: i32) {
        BasicBlock::set_loop_number(block, loop_number);
    }

    #[inline]
    pub unsafe fn has_loop_number(block: *mut BasicBlock) -> bool { BasicBlock::loop_number(block) >= 0 }

    /// We only need this special sentinel because some tests use the schedule's
    /// end block in actual control flow (e.g. with end having successors).
    #[inline]
    pub unsafe fn beyond_end_sentinel(this: *mut Self) -> *mut BasicBlock {
        if (*this).beyond_end.is_null() {
            let id = BasicBlockId::from_int(-1);
            (*this).beyond_end =
                Zone::make_basic_block(Schedule::zone((*this).schedule), Schedule::zone((*this).schedule), id);
        }
        (*this).beyond_end
    }

    /// Compute special RPO for the control flow graph between {entry} and {end},
    /// mutating any existing order so that the result is still valid.
    #[inline]
    pub unsafe fn compute_and_insert_special_rpo(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        // RPO should not have been serialized for this schedule yet.
        let _cmp = cmp_eq_impl_i32(Self::BLOCK_UNVISITED1, BasicBlock::loop_number(Schedule::start((*this).schedule)));
        rt::check!(_cmp, v8_fatal, c"kBlockUnvisited1 == schedule_->start()->loop_number()");
        let _cmp = cmp_eq_impl_i32(Self::BLOCK_UNVISITED1, BasicBlock::rpo_number(Schedule::start((*this).schedule)));
        rt::check!(_cmp, v8_fatal, c"kBlockUnvisited1 == schedule_->start()->rpo_number()");
        check_eq!(
            0,
            ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order((*this).schedule)) as i32,
            c"0 == static_cast<int>(schedule_->rpo_order()->size())"
        );
        // Find correct insertion point within existing order.
        let insertion_point = BasicBlock::rpo_next(entry);
        let mut order = insertion_point;
        // Perform an iterative RPO traversal using an explicit stack,
        // recording backedges that form cycles. O(|B|).
        ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::resize_usize_2(
            &raw mut (*this).stack,
            Schedule::basic_block_count((*this).schedule).wrapping_sub((*this).previous_block_count),
        );
        (*this).previous_block_count = Schedule::basic_block_count((*this).schedule);
        let mut stack_depth = Self::push(this, 0, entry, Self::BLOCK_UNVISITED1);
        let mut num_loops = ZoneVector::<SpecialRPONumbererLoopInfo>::size(&raw const (*this).loops) as i32;
        while stack_depth > 0 {
            let current = stack_depth - 1;
            let frame =
                ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(&raw mut (*this).stack, current as usize);
            if (*frame).block != end && (*frame).index < BasicBlock::successor_count((*frame).block) {
                // Process the next successor.
                let mut succ = BasicBlock::successor_at((*frame).block, {
                    let v = (*frame).index;
                    (*frame).index = v.wrapping_add(1);
                    v
                });
                if BasicBlock::rpo_number(succ) == Self::BLOCK_VISITED1 {
                    continue;
                }
                if BasicBlock::rpo_number(succ) == Self::BLOCK_ON_STACK {
                    // The successor is on the stack, so this is a backedge (cycle).
                    ZoneVectorBasicBlock::push_back_move_3(
                        &raw mut (*this).backedges,
                        &mut pair::<*mut BasicBlock, usize>::with_u1((*frame).block, (*frame).index.wrapping_sub(1)),
                    );
                    if !Self::has_loop_number(succ) {
                        // Assign a new loop number to the header if it doesn't have one.
                        Self::set_loop_number(succ, num_loops);
                        num_loops = num_loops.wrapping_add(1);
                    }
                } else {
                    // Push the successor onto the stack.
                    stack_depth = Self::push(this, stack_depth, succ, Self::BLOCK_UNVISITED1);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = Self::push_front(this, order, (*frame).block);
                BasicBlock::set_rpo_number((*frame).block, Self::BLOCK_VISITED1);
                stack_depth = stack_depth.wrapping_sub(1);
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops > ZoneVector::<SpecialRPONumbererLoopInfo>::size(&raw const (*this).loops) as i32 {
            // Otherwise, compute the loop information from the backedges in order
            // to perform a traversal that groups loop bodies together.
            Self::compute_loop_info(this, &raw mut (*this).stack, num_loops as usize, &raw mut (*this).backedges);
            // Initialize the "loop stack". Note the entry could be a loop header.
            let mut loop_: *mut SpecialRPONumbererLoopInfo = if Self::has_loop_number(entry) {
                ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                    &raw mut (*this).loops,
                    Self::get_loop_number(entry) as usize,
                )
            } else {
                std::ptr::null_mut::<SpecialRPONumbererLoopInfo>()
            };
            order = insertion_point;
            // Perform an iterative post-order traversal, visiting loop bodies before
            // edges that lead out of loops. Visits each block once, but linking loop
            // sections together is linear in the loop size, so overall is
            // O(|B| + max(loop_depth) * max(|loop|))
            stack_depth = Self::push(this, 0, entry, Self::BLOCK_UNVISITED2);
            while stack_depth > 0 {
                let frame = ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(
                    &raw mut (*this).stack,
                    (stack_depth - 1) as usize,
                );
                let block = (*frame).block;
                let mut succ: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
                if block != end && (*frame).index < BasicBlock::successor_count(block) {
                    // Process the next normal successor.
                    let v = (*frame).index;
                    (*frame).index = v.wrapping_add(1);
                    succ = BasicBlock::successor_at(block, v);
                } else if Self::has_loop_number(block) {
                    // Process additional outgoing edges from the loop header.
                    if BasicBlock::rpo_number(block) == Self::BLOCK_ON_STACK {
                        // Finish the loop body the first time the header is left on the
                        // stack.
                        (*loop_).start = Self::push_front(this, order, block);
                        order = (*loop_).end;
                        BasicBlock::set_rpo_number(block, Self::BLOCK_VISITED2);
                        // Pop the loop stack and continue visiting outgoing edges within
                        // the context of the outer loop, if any.
                        loop_ = (*loop_).prev;
                        // We leave the loop header on the stack; the rest of this iteration
                        // and later iterations will go through its outgoing edges list.
                    }
                    // Use the next outgoing edge if there are any.
                    let outgoing_index = (*frame).index.wrapping_sub(BasicBlock::successor_count(block));
                    let info = ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                        &raw mut (*this).loops,
                        Self::get_loop_number(block) as usize,
                    );
                    if block != entry
                        && !(*info).outgoing.is_null()
                        && outgoing_index < ZoneVector::<*mut BasicBlock>::size((*info).outgoing)
                    {
                        succ = *ZoneVector::<*mut BasicBlock>::at((*info).outgoing, outgoing_index);
                        (*frame).index = (*frame).index.wrapping_add(1);
                    }
                }
                if !succ.is_null() {
                    // Process the next successor.
                    if BasicBlock::rpo_number(succ) == Self::BLOCK_ON_STACK {
                        continue;
                    }
                    if BasicBlock::rpo_number(succ) == Self::BLOCK_VISITED2 {
                        continue;
                    }
                    if !loop_.is_null() && !BitVector::contains((*loop_).members, BasicBlock::id(succ).to_int()) {
                        // The successor is not in the current loop or any nested loop.
                        // Add it to the outgoing edges of this loop and visit it later.
                        SpecialRPONumbererLoopInfo::add_outgoing(loop_, (*this).zone, succ);
                    } else {
                        // Push the successor onto the stack.
                        stack_depth = Self::push(this, stack_depth, succ, Self::BLOCK_UNVISITED2);
                        if Self::has_loop_number(succ) {
                            // Push the inner loop onto the loop stack.
                            let next = ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                                &raw mut (*this).loops,
                                Self::get_loop_number(succ) as usize,
                            );
                            (*next).end = order;
                            (*next).prev = loop_;
                            loop_ = next;
                        }
                    }
                } else {
                    // Finished with all successors of the current block.
                    if Self::has_loop_number(block) {
                        // If we are going to pop a loop header, then add its entire body.
                        let info = ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                            &raw mut (*this).loops,
                            Self::get_loop_number(block) as usize,
                        );
                        let mut b = (*info).start;
                        loop {
                            if BasicBlock::rpo_next(b) == (*info).end {
                                BasicBlock::set_rpo_next(b, order);
                                (*info).end = order;
                                break;
                            }
                            b = BasicBlock::rpo_next(b);
                        }
                        order = (*info).start;
                    } else {
                        // Pop a single node off the stack and add it to the order.
                        order = Self::push_front(this, order, block);
                        BasicBlock::set_rpo_number(block, Self::BLOCK_VISITED2);
                    }
                    stack_depth = stack_depth.wrapping_sub(1);
                }
            }
        }
        // Publish new order the first time.
        if (*this).order.is_null() {
            (*this).order = order;
        }
        // Compute the correct loop headers and set the correct loop ends.
        let mut current_loop: *mut SpecialRPONumbererLoopInfo = std::ptr::null_mut::<SpecialRPONumbererLoopInfo>();
        let mut current_header = BasicBlock::loop_header(entry);
        let mut loop_depth = BasicBlock::loop_depth(entry);
        if BasicBlock::is_loop_header(entry) {
            loop_depth = loop_depth.wrapping_sub(1); // Entry might be a loop header.
        }
        let mut b = order;
        while b != insertion_point {
            let current = b;
            // Reset BasicBlock::rpo_number again.
            BasicBlock::set_rpo_number(current, Self::BLOCK_UNVISITED1);
            // Finish the previous loop(s) if we just exited them.
            while !current_header.is_null() && current == BasicBlock::loop_end(current_header) {
                current_loop = (*current_loop).prev;
                current_header =
                    if current_loop.is_null() { std::ptr::null_mut::<BasicBlock>() } else { (*current_loop).header };
                loop_depth = loop_depth.wrapping_sub(1);
            }
            BasicBlock::set_loop_header(current, current_header);
            // Push a new loop onto the stack if this loop is a loop header.
            if Self::has_loop_number(current) {
                loop_depth = loop_depth.wrapping_add(1);
                current_loop = ZoneVector::<SpecialRPONumbererLoopInfo>::index(
                    &raw mut (*this).loops,
                    Self::get_loop_number(current) as usize,
                );
                let loop_end = (*current_loop).end;
                BasicBlock::set_loop_end(
                    current,
                    if loop_end.is_null() { Self::beyond_end_sentinel(this) } else { loop_end },
                );
                current_header = (*current_loop).header;
                trace!(
                    c"id:%d is a loop header, increment loop depth to %d\n".as_ptr(),
                    BasicBlock::id(current).to_int(),
                    loop_depth
                );
            }
            BasicBlock::set_loop_depth(current, loop_depth);
            if BasicBlock::loop_header(current).is_null() {
                trace!(
                    c"id:%d is not in a loop (depth == %d)\n".as_ptr(),
                    BasicBlock::id(current).to_int(),
                    BasicBlock::loop_depth(current)
                );
            } else if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"id:%d has loop header id:%d, (depth == %d)\n".as_ptr(),
                    rt::va!(
                        BasicBlock::id(current).to_int(),
                        BasicBlock::id(BasicBlock::loop_header(current)).to_int(),
                        BasicBlock::loop_depth(current)
                    ),
                );
            }
            b = BasicBlock::rpo_next(b);
        }
    }

    /// Computes loop membership from the backedges of the control flow graph.
    #[inline]
    pub unsafe fn compute_loop_info(
        this: *mut Self,
        queue: *mut ZoneVector<SpecialRPONumbererSpecialRPOStackFrame>,
        num_loops: usize,
        backedges: *mut ZoneVectorBasicBlock,
    ) {
        // Extend existing loop membership vectors.
        for loop_ in rt::each(
            ZoneVector::<SpecialRPONumbererLoopInfo>::begin(&raw mut (*this).loops),
            ZoneVector::<SpecialRPONumbererLoopInfo>::end(&raw mut (*this).loops),
        ) {
            BitVector::resize((*loop_).members, Schedule::basic_block_count((*this).schedule) as i32, (*this).zone);
        }
        // Extend loop information vector.
        ZoneVector::<SpecialRPONumbererLoopInfo>::resize_with_value(
            &raw mut (*this).loops,
            num_loops,
            &rt::zeroed!(SpecialRPONumbererLoopInfo),
        );
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * max(|loop|)
        let mut i: usize = 0;
        while i < ZoneVectorBasicBlock::size(backedges) {
            let member = (*ZoneVectorBasicBlock::at(backedges, i)).first;
            let header = BasicBlock::successor_at(member, (*ZoneVectorBasicBlock::at(backedges, i)).second);
            let loop_num = Self::get_loop_number(header) as usize;
            if (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).header.is_null() {
                (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).header = header;
                (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).members =
                    Zone::make_bit_vector(
                        (*this).zone,
                        Schedule::basic_block_count((*this).schedule) as i32,
                        (*this).zone,
                    );
            }
            let mut queue_length: i32 = 0;
            if member != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                if !BitVector::contains(
                    (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).members,
                    BasicBlock::id(member).to_int(),
                ) {
                    BitVector::add(
                        (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).members,
                        BasicBlock::id(member).to_int(),
                    );
                }
                let v = queue_length;
                queue_length = v.wrapping_add(1);
                (*ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(queue, v as usize)).block = member;
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while queue_length > 0 {
                queue_length -= 1;
                let block =
                    (*ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(queue, queue_length as usize)).block;
                let mut j: usize = 0;
                while j < BasicBlock::predecessor_count(block) {
                    let pred = BasicBlock::predecessor_at(block, j);
                    if pred != header {
                        if !BitVector::contains(
                            (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num))
                                .members,
                            BasicBlock::id(pred).to_int(),
                        ) {
                            BitVector::add(
                                (*ZoneVector::<SpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num))
                                    .members,
                                BasicBlock::id(pred).to_int(),
                            );
                            let v = queue_length;
                            queue_length = v.wrapping_add(1);
                            (*ZoneVector::<SpecialRPONumbererSpecialRPOStackFrame>::index(queue, v as usize)).block =
                                pred;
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
    pub unsafe fn compute_special_rpo(zone: *mut Zone, schedule: *mut Schedule) -> *mut ZoneVector<*mut BasicBlock> {
        rt::local!(numberer = SpecialRPONumberer::construct(zone, schedule));
        SpecialRPONumberer::compute_special_rpo(numberer);
        SpecialRPONumberer::serialize_rpo_into_schedule(numberer);
        Schedule::rpo_order(schedule)
    }

    pub unsafe fn compute_special_rpo_numbering(this: *mut Self) {
        trace!(c"--- COMPUTING SPECIAL RPO ----------------------------------\n".as_ptr());
        // Compute the special reverse-post-order for basic blocks.
        (*this).special_rpo = Zone::make_special_rpo_numberer((*this).zone, (*this).zone, (*this).schedule);
        SpecialRPONumberer::compute_special_rpo((*this).special_rpo);
    }

    /// Returns the common dominator of {b1} and {b2} if it can be found in
    /// {common_dominator_cache}, or nullptr otherwise.
    /// Not meant to be called directly, only from {get_common_dominator}.
    pub unsafe fn get_common_dominator_if_cached(
        this: *mut Self,
        b1: *mut BasicBlock,
        b2: *mut BasicBlock,
    ) -> *mut BasicBlock {
        let entry1 = MapI32ZoneMapPtr::find(&raw mut (*this).common_dominator_cache.base, &BasicBlock::id(b1).to_int());
        if eq::<i32, *mut ZoneMap<i32, *mut BasicBlock>, __tree_node<ValueTypeI32ZoneMapPtr, PairI32ConstI32ZoneMapPtr>>(
            entry1,
            MapI32ZoneMapPtr::end(&raw mut (*this).common_dominator_cache.base),
        ) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        let entry2 = MapBasicBlock::find(
            (*__map_iterator::<TreeIteratorI32ZoneMapPtr>::arrow(&raw const entry1)).second as *mut MapBasicBlock,
            &BasicBlock::id(b2).to_int(),
        );
        if eq::<i32, *mut BasicBlock, TreeNodeBasicBlock>(
            entry2,
            MapBasicBlock::end(
                (*__map_iterator::<TreeIteratorI32ZoneMapPtr>::arrow(&raw const entry1)).second as *mut MapBasicBlock,
            ),
        ) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        (*__map_iterator::<TreeIteratorBasicBlock>::arrow(&raw const entry2)).second
    }

    /// Uses {common_dominator_cache} to speed up repeated calls.
    pub unsafe fn get_common_dominator(
        this: *mut Self,
        mut b1: *mut BasicBlock,
        mut b2: *mut BasicBlock,
    ) -> *mut BasicBlock {
        // A very common fast case:
        if b1 == b2 {
            return b1;
        }
        // Try to find the common dominator by walking, if there is a chance of
        // finding it quickly.
        let cache_granularity: i32 = 63;
        let depth_difference = BasicBlock::dominator_depth(b1).wrapping_sub(BasicBlock::dominator_depth(b2));
        if depth_difference > -cache_granularity && depth_difference < cache_granularity {
            for _ in 0..cache_granularity {
                if BasicBlock::dominator_depth(b1) < BasicBlock::dominator_depth(b2) {
                    b2 = BasicBlock::dominator(b2);
                } else {
                    b1 = BasicBlock::dominator(b1);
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
        if BasicBlock::dominator_depth(b1) < BasicBlock::dominator_depth(b2) {
            swap_ref::<*mut BasicBlock>(&raw mut b1, &raw mut b2);
        }
        while (BasicBlock::dominator_depth(b1) & cache_granularity) != 0 {
            if BasicBlock::dominator_depth(b1) > BasicBlock::dominator_depth(b2) {
                b1 = BasicBlock::dominator(b1);
            } else {
                b2 = BasicBlock::dominator(b2);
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
            if (BasicBlock::dominator_depth(b1) & cache_granularity) == 0 {
                let maybe_cache_hit = Self::get_common_dominator_if_cached(this, b1, b2);
                if !maybe_cache_hit.is_null() {
                    b2 = maybe_cache_hit;
                    b1 = b2;
                    break;
                } else if new_cache_entries_cursor < max_new_cache_entries {
                    let v = new_cache_entries_cursor;
                    new_cache_entries_cursor += 1;
                    *(new_cache_entries as *mut i32).offset(v as isize) = BasicBlock::id(b1).to_int();
                    let v_2 = new_cache_entries_cursor;
                    new_cache_entries_cursor = v_2.wrapping_add(1);
                    *(new_cache_entries as *mut i32).offset(v_2 as isize) = BasicBlock::id(b2).to_int();
                }
            }
            if BasicBlock::dominator_depth(b1) > BasicBlock::dominator_depth(b2) {
                b1 = BasicBlock::dominator(b1);
            } else {
                b2 = BasicBlock::dominator(b2);
            }
        }
        // Lastly, create new cache entries we noted down earlier.
        let result = b1;
        let mut i: i32 = 0;
        while i < new_cache_entries_cursor {
            let id1 = *(new_cache_entries as *mut i32).offset(i as isize);
            i += 1;
            let id2 = *(new_cache_entries as *mut i32).offset(i as isize);
            i = i.wrapping_add(1);
            let entry = MapI32ZoneMapPtr::find(&raw mut (*this).common_dominator_cache.base, &raw const id1);
            let mapping: *mut ZoneMap<i32, *mut BasicBlock>;
            if eq::<
                i32,
                *mut ZoneMap<i32, *mut BasicBlock>,
                __tree_node<ValueTypeI32ZoneMapPtr, PairI32ConstI32ZoneMapPtr>,
            >(entry, MapI32ZoneMapPtr::end(&raw mut (*this).common_dominator_cache.base))
            {
                mapping = Zone::make_zone::<ZoneMap<i32, *mut BasicBlock>>((*this).zone, (*this).zone);
                *MapI32ZoneMapPtr::index(&raw mut (*this).common_dominator_cache.base, &raw const id1) = mapping;
            } else {
                mapping = (*__map_iterator::<TreeIteratorI32ZoneMapPtr>::arrow(&raw const entry)).second;
            }
            // If there was an existing entry, we would have found it earlier.
            MapBasicBlock::insert_pair_3::<(), ()>(
                mapping as *mut MapBasicBlock,
                &mut pair::<i32, *mut BasicBlock>::with_u1(id2, result),
            );
        }
        result
    }

    pub unsafe fn propagate_immediate_dominators(mut block: *mut BasicBlock) {
        // nop
        while !block.is_null() {
            let mut pred = ZoneVector::<*mut BasicBlock>::begin(BasicBlock::predecessors(block));
            let end = ZoneVector::<*mut BasicBlock>::end(BasicBlock::predecessors(block));
            let mut dominator = *pred;
            let mut deferred = BasicBlock::deferred(dominator);
            // For multiple predecessors, walk up the dominator tree until a common
            // dominator is found. Visitation order guarantees that all predecessors
            // except for backwards edges have been visited.
            // We use a one-element cache for previously-seen dominators. This gets
            // hit a lot for functions that have long chains of diamonds, and in
            // those cases turns quadratic into linear complexity.
            let mut cache: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
            pred = pred.add(1);
            while pred != end {
                'next: {
                    // Don't examine backwards edges.
                    if BasicBlock::dominator_depth(*pred) < 0 {
                        break 'next;
                    }
                    if BasicBlock::dominator_depth(*pred) > 3
                        && (BasicBlock::dominator(BasicBlock::dominator(*pred)) == cache
                            || BasicBlock::dominator(BasicBlock::dominator(BasicBlock::dominator(*pred))) == cache)
                    {
                        // Nothing to do, the last iteration covered this case.
                    } else {
                        dominator = BasicBlock::get_common_dominator(dominator, *pred);
                    }
                    cache = BasicBlock::dominator(*pred);
                    deferred = deferred & BasicBlock::deferred(*pred);
                }
                pred = pred.add(1);
            }
            BasicBlock::set_dominator(block, dominator);
            BasicBlock::set_dominator_depth(block, BasicBlock::dominator_depth(dominator).wrapping_add(1));
            BasicBlock::set_deferred(block, deferred | BasicBlock::deferred(block));
            trace!(
                c"Block id:%d's idom is id:%d, depth = %d\n".as_ptr(),
                BasicBlock::id(block).to_int(),
                BasicBlock::id(dominator).to_int(),
                BasicBlock::dominator_depth(block)
            );
            block = BasicBlock::rpo_next(block);
        }
    }

    /// Computes the dominator tree on an existing schedule that has RPO computed.
    pub unsafe fn generate_dominator_tree_with_schedule(schedule: *mut Schedule) {
        // Seed start block to be the first dominator.
        BasicBlock::set_dominator_depth(Schedule::start(schedule), 0);
        // Build the block dominator tree resulting from the above seed.
        Self::propagate_immediate_dominators(BasicBlock::rpo_next(Schedule::start(schedule)));
    }

    pub unsafe fn generate_dominator_tree(this: *mut Self) {
        trace!(c"--- IMMEDIATE BLOCK DOMINATORS -----------------------------\n".as_ptr());
        Self::generate_dominator_tree_with_schedule((*this).schedule);
    }
}

// -----------------------------------------------------------------------------
// Phase 3: Prepare use counts for nodes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareUsesVisitor {
    pub scheduler: *mut Scheduler,
    pub schedule: *mut Schedule,
    pub graph: *mut TFGraph,
    pub visited: BitVector,
    pub stack: ZoneStack<*mut Node>,
}

impl PrepareUsesVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStack::<*mut Node>::destroy::<64, 64>(&raw mut (*this).stack); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, scheduler: *mut Scheduler, graph: *mut TFGraph, zone: *mut Zone) {
        (*this).scheduler = scheduler;
        (*this).schedule = (*scheduler).schedule;
        (*this).graph = graph;
        BitVector::construct_with_length(&raw mut (*this).visited, TFGraph::node_count((*this).graph) as i32, zone);
        (*this).stack = ZoneStack::<*mut Node>::new(zone);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Self::initialize_placement(this, TFGraph::end((*this).graph));
        while !StackNode::empty_2(&raw const (*this).stack.base) {
            let node = *StackNode::top_2::<64>(&raw mut (*this).stack.base);
            StackNode::pop::<64>(&raw mut (*this).stack.base);
            Self::visit_inputs(this, node);
        }
    }

    #[inline]
    pub unsafe fn initialize_placement(this: *mut Self, node: *mut Node) {
        trace!(c"Pre #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
        if matches!(Scheduler::initialize_placement((*this).scheduler, node), SchedulerPlacement::Fixed) {
            // Fixed nodes are always roots for schedule late.
            ZoneVector::<*mut Node>::push_back(&raw mut (*(*this).scheduler).schedule_root_nodes, &raw const node);
            if !Schedule::is_scheduled((*this).schedule, node) {
                // Make sure root nodes are scheduled in their respective blocks.
                trace!(
                    c"Scheduling fixed position node #%d:%s\n".as_ptr(),
                    Node::id(node),
                    Operator::mnemonic(Node::op(node))
                );
                let opcode = Node::opcode(node);
                let block: *mut BasicBlock = if matches!(opcode, IrOpcodeValue::Parameter) {
                    Schedule::start((*this).schedule)
                } else {
                    Schedule::block((*this).schedule, NodeProperties::get_control_input(node, 0))
                };
                Schedule::add_node((*this).schedule, block, node);
            }
        }
        StackNode::push::<64>(&raw mut (*this).stack.base, &raw const node);
        BitVector::add(&raw mut (*this).visited, Node::id(node) as i32);
    }

    #[inline]
    pub unsafe fn visit_inputs(this: *mut Self, node: *mut Node) {
        let is_scheduled = Schedule::is_scheduled((*this).schedule, node);
        let coupled_control_edge = Scheduler::get_coupled_control_edge((*this).scheduler, node);
        let range = Node::input_edges(node);
        let mut begin = InputEdges::begin(&raw const range);
        let end = InputEdges::end(&raw const range);
        while begin.ne(end) {
            let edge = begin.deref();
            let to = edge.to();
            if !Self::visited(this, to) {
                Self::initialize_placement(this, to);
            }
            if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"PostEdge #%d:%s->#%d:%s\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(to),
                        Operator::mnemonic(Node::op(to))
                    ),
                );
            }
            if !is_scheduled && ne_i32(&edge.index(), &raw const coupled_control_edge) {
                Scheduler::increment_unscheduled_use_count((*this).scheduler, to, node);
            }
            InputEdgesIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn visited(this: *mut Self, node: *mut Node) -> bool {
        BitVector::contains(&raw const (*this).visited, Node::id(node) as i32)
    }
}

impl rt::Destroy for PrepareUsesVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareUsesVisitor) { PrepareUsesVisitor::destroy(this) }
}

impl Scheduler {
    pub unsafe fn prepare_uses(this: *mut Self) {
        trace!(c"--- PREPARE USES -------------------------------------------\n".as_ptr());
        // Count the uses of every node, which is used to ensure that all of a
        // node's uses are scheduled before the node itself.
        rt::object!(prepare_uses = PrepareUsesVisitor::construct(this, (*this).graph, (*this).zone));
        PrepareUsesVisitor::run(prepare_uses);
    }
}

// -----------------------------------------------------------------------------
// Phase 4: Schedule nodes early.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleEarlyNodeVisitor {
    pub scheduler: *mut Scheduler,
    pub schedule: *mut Schedule,
    pub queue: ZoneQueue<*mut Node>,
}

impl ScheduleEarlyNodeVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneQueue::<*mut Node>::destroy::<64, 64>(&raw mut (*this).queue); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, scheduler: *mut Scheduler) -> Self {
        Self { scheduler, schedule: (*scheduler).schedule, queue: ZoneQueue::<*mut Node>::new(zone) }
    }

    /// Run the schedule early algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn run(this: *mut Self, roots: *mut ZoneVector<*mut Node>) {
        for root in rt::values(ZoneVector::<*mut Node>::begin(roots), ZoneVector::<*mut Node>::end(roots)) {
            QueueNodePtrZoneDeque::push(&raw mut (*this).queue.base, &raw const root);
        }
        while !QueueNodePtrZoneDeque::empty_2(&raw const (*this).queue.base) {
            TickCounter::tick_and_maybe_enter_safepoint((*(*this).scheduler).tick_counter);
            Self::visit_node(this, *QueueNodePtrZoneDeque::front_2(&raw mut (*this).queue.base));
            QueueNodePtrZoneDeque::pop::<64>(&raw mut (*this).queue.base);
        }
    }

    /// Visits one node from the queue and propagates its current schedule early
    /// position to all uses. This in turn might push more nodes onto the queue.
    #[inline]
    pub unsafe fn visit_node(this: *mut Self, node: *mut Node) {
        let data = Scheduler::get_data((*this).scheduler, node);
        // Fixed nodes already know their schedule early position.
        if matches!(Scheduler::get_placement((*this).scheduler, node), SchedulerPlacement::Fixed) {
            (*data).minimum_block = Schedule::block((*this).schedule, node);
            if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"Fixing #%d:%s minimum_block = id:%d, dominator_depth = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        BasicBlock::id((*data).minimum_block).to_int(),
                        BasicBlock::dominator_depth((*data).minimum_block)
                    ),
                );
            }
        }
        // No need to propagate unconstrained schedule early positions.
        if (*data).minimum_block == Schedule::start((*this).schedule) {
            return;
        }
        // Propagate schedule early position.
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if Scheduler::is_live((*this).scheduler, use_) {
                Self::propagate_minimum_position_to_node(this, (*data).minimum_block, use_);
            }
            UsesConstIterator::inc(&raw mut begin);
        }
    }

    /// Propagates {block} as another minimum position into the given {node}. This
    /// has the net effect of computing the minimum dominator block of {node} that
    /// still post-dominates all inputs to {node} when the queue is processed.
    #[inline]
    pub unsafe fn propagate_minimum_position_to_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        let data = Scheduler::get_data((*this).scheduler, node);
        // No need to propagate to fixed node, it's guaranteed to be a root.
        if matches!(Scheduler::get_placement((*this).scheduler, node), SchedulerPlacement::Fixed) {
            return;
        }
        // Coupled nodes influence schedule early position of their control.
        if matches!(Scheduler::get_placement((*this).scheduler, node), SchedulerPlacement::Coupled) {
            let control = NodeProperties::get_control_input(node, 0);
            Self::propagate_minimum_position_to_node(this, block, control);
        }
        // Propagate new position if it is deeper down the dominator tree than the
        // current. Note that all inputs need to have minimum block position inside
        // the dominator chain of {node}'s minimum block position.
        if BasicBlock::dominator_depth(block) > BasicBlock::dominator_depth((*data).minimum_block) {
            (*data).minimum_block = block;
            QueueNodePtrZoneDeque::push(&raw mut (*this).queue.base, &raw const node);
            if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
                print_f(
                    c"Propagating #%d:%s minimum_block = id:%d, dominator_depth = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        BasicBlock::id((*data).minimum_block).to_int(),
                        BasicBlock::dominator_depth((*data).minimum_block)
                    ),
                );
            }
        }
    }
}

impl rt::Destroy for ScheduleEarlyNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleEarlyNodeVisitor) { ScheduleEarlyNodeVisitor::destroy(this) }
}

impl Scheduler {
    pub unsafe fn schedule_early(this: *mut Self) {
        if !SpecialRPONumberer::has_loop_blocks((*this).special_rpo) {
            trace!(c"--- NO LOOPS SO SKIPPING SCHEDULE EARLY --------------------\n".as_ptr());
            return;
        }
        trace!(c"--- SCHEDULE EARLY -----------------------------------------\n".as_ptr());
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            trace!(c"roots: ".as_ptr());
            for node in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*this).schedule_root_nodes),
                ZoneVector::<*mut Node>::end(&raw mut (*this).schedule_root_nodes),
            ) {
                trace!(c"#%d:%s ".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            }
            trace!(c"\n".as_ptr());
        }
        // Compute the minimum block for each node thereby determining the earliest
        // position each node could be placed within a valid schedule.
        rt::scoped!(
            ScheduleEarlyNodeVisitor,
            schedule_early_visitor = ScheduleEarlyNodeVisitor::new((*this).zone, this)
        );
        ScheduleEarlyNodeVisitor::run(&raw mut schedule_early_visitor, &raw mut (*this).schedule_root_nodes);
    }
}

// -----------------------------------------------------------------------------
// Phase 5: Schedule nodes late.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleLateNodeVisitor {
    pub zone: *mut Zone,
    pub scheduler: *mut Scheduler,
    pub schedule: *mut Schedule,
    pub marked: BitVector,
    pub marking_queue: ZoneDeque<*mut BasicBlock>,
}

impl ScheduleLateNodeVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneDeque::<*mut BasicBlock>::destroy::<64, 64>(&raw mut (*this).marking_queue);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone = zone;
        (*this).scheduler = scheduler;
        (*this).schedule = (*(*this).scheduler).schedule;
        BitVector::construct(&raw mut (*this).marked);
        (*this).marking_queue = ZoneDeque::<*mut BasicBlock>::new((*scheduler).zone);
    }

    /// Run the schedule late algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn run(this: *mut Self, roots: *mut ZoneVector<*mut Node>) {
        for root in rt::values(ZoneVector::<*mut Node>::begin(roots), ZoneVector::<*mut Node>::end(roots)) {
            Self::process_queue(this, root);
        }
    }

    #[inline]
    pub unsafe fn process_queue(this: *mut Self, root: *mut Node) {
        let queue = &raw mut (*(*this).scheduler).schedule_queue;
        let range = Node::inputs(root);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut node = begin.deref();
                // Don't schedule coupled nodes on their own.
                if matches!(Scheduler::get_placement((*this).scheduler, node), SchedulerPlacement::Coupled) {
                    node = NodeProperties::get_control_input(node, 0);
                }
                // Test schedulability condition by looking at unscheduled use count.
                if (*Scheduler::get_data((*this).scheduler, node)).unscheduled_count != 0 {
                    break 'next;
                }
                QueueNodePtrZoneDeque::push(queue as *mut QueueNodePtrZoneDeque, &raw const node);
                loop {
                    TickCounter::tick_and_maybe_enter_safepoint((*(*this).scheduler).tick_counter);
                    let n = *QueueNodePtrZoneDeque::front_2(queue as *mut QueueNodePtrZoneDeque);
                    QueueNodePtrZoneDeque::pop::<64>(queue as *mut QueueNodePtrZoneDeque);
                    Self::visit_node(this, n);
                    if QueueNodePtrZoneDeque::empty_2(queue as *const QueueNodePtrZoneDeque) {
                        break;
                    }
                }
            }
            InputsConstIterator::inc(&raw mut begin);
        }
    }

    /// Visits one node from the queue of schedulable nodes and determines its
    /// schedule late position. Also hoists nodes out of loops to find a more
    /// optimal scheduling position.
    #[inline]
    pub unsafe fn visit_node(this: *mut Self, node: *mut Node) {
        // Don't schedule nodes that are already scheduled.
        if Schedule::is_scheduled((*this).schedule, node) {
            return;
        }
        // Determine the dominating block for all of the uses of this node. It is
        // the latest block that this node can be scheduled in.
        trace!(c"Scheduling #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
        let mut block = Self::get_common_dominator_of_uses(this, node);
        // The schedule early block dominates the schedule late block.
        let min_block = (*Scheduler::get_data((*this).scheduler, node)).minimum_block;
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            print_f(
                c"Schedule late of #%d:%s is id:%d at loop depth %d, minimum = id:%d\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::id(block).to_int(),
                    BasicBlock::loop_depth(block),
                    BasicBlock::id(min_block).to_int()
                ),
            );
        }
        // Hoist nodes out of loops if possible. Nodes can be hoisted iteratively
        // into enclosing loop pre-headers until they would precede their schedule
        // early position.
        let mut hoist_block = Self::get_hoist_block(this, block);
        if !hoist_block.is_null() && BasicBlock::dominator_depth(hoist_block) >= BasicBlock::dominator_depth(min_block)
        {
            loop {
                trace!(
                    c"  hoisting #%d:%s to block id:%d\n".as_ptr(),
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::id(hoist_block).to_int()
                );
                block = hoist_block;
                hoist_block = Self::get_hoist_block(this, hoist_block);
                if !(!hoist_block.is_null()
                    && BasicBlock::dominator_depth(hoist_block) >= BasicBlock::dominator_depth(min_block))
                {
                    break;
                }
            }
        } else if bitand_4::<SchedulerFlag, u32>((*(*this).scheduler).flags, SchedulerFlag::SplitNodes).to_u32() != 0 {
            // Split the {node} if beneficial and return the new {block} for it.
            block = Self::split_node(this, block, node);
        }
        // Schedule the node or a floating control structure.
        if IrOpcode::is_merge_opcode(Node::opcode(node)) {
            Self::schedule_floating_control(this, block, node);
        } else if matches!(Node::opcode(node), IrOpcodeValue::FinishRegion) {
            Self::schedule_region(this, block, node);
        } else {
            Self::schedule_node(this, block, node);
        }
    }

    #[inline]
    pub unsafe fn is_marked(this: *const Self, block: *mut BasicBlock) -> bool {
        BitVector::contains(&raw const (*this).marked, BasicBlock::id(block).to_int())
    }

    #[inline]
    pub unsafe fn mark(this: *mut Self, block: *mut BasicBlock) {
        BitVector::add(&raw mut (*this).marked, BasicBlock::id(block).to_int());
    }

    /// Mark {block} and push its non-marked predecessor on the marking queue.
    #[inline]
    pub unsafe fn mark_block(this: *mut Self, block: *mut BasicBlock) {
        Self::mark(this, block);
        let range = BasicBlock::predecessors(block);
        for pred_block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            if Self::is_marked(this, pred_block) {
                continue;
            }
            DequeRecyclingZoneAllocator::<*mut BasicBlock>::push_back::<64>(
                &raw mut (*this).marking_queue.base,
                &raw const pred_block,
            );
        }
    }

    #[inline]
    pub unsafe fn split_node(this: *mut Self, mut block: *mut BasicBlock, node: *mut Node) -> *mut BasicBlock {
        // For now, we limit splitting to pure nodes.
        if !Operator::has_property(Node::op(node), OperatorProperty::Pure) {
            return block;
        }
        // TODO(titzer): fix the special case of splitting of projections.
        if matches!(Node::opcode(node), IrOpcodeValue::Projection) {
            return block;
        }
        // The {block} is common dominator of all uses of {node}, so we cannot
        // split anything unless the {block} has at least two successors.
        if BasicBlock::successor_count(block) < 2 {
            return block;
        }
        // Clear marking bits.
        BitVector::clear(&raw mut (*this).marked);
        let new_size = Schedule::basic_block_count((*this).schedule).wrapping_add(1) as i32;
        if BitVector::length(&raw const (*this).marked) < new_size {
            BitVector::resize(&raw mut (*this).marked, new_size, (*(*this).scheduler).zone);
        }
        // Check if the {node} has uses in {block}.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let mut edge = begin.deref();
                if !Scheduler::is_live((*this).scheduler, edge.from()) {
                    break 'next;
                }
                let mut use_block = Self::get_block_for_use(this, edge);
                if use_block.is_null() || Self::is_marked(this, use_block) {
                    break 'next;
                }
                if use_block == block {
                    trace!(
                        c"  not splitting #%d:%s, it is used in id:%d\n".as_ptr(),
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        BasicBlock::id(block).to_int()
                    );
                    DequeRecyclingZoneAllocator::<*mut BasicBlock>::clear::<64, 64>(
                        &raw mut (*this).marking_queue.base,
                    );
                    return block;
                }
                Self::mark_block(this, use_block);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        // Compute transitive marking closure; a block is marked if all its
        // successors are marked.
        loop {
            'next: {
                let top_block =
                    *DequeRecyclingZoneAllocator::<*mut BasicBlock>::front::<64>(&raw mut (*this).marking_queue.base);
                DequeRecyclingZoneAllocator::<*mut BasicBlock>::pop_front::<64>(&raw mut (*this).marking_queue.base);
                if Self::is_marked(this, top_block) {
                    break 'next;
                }
                let mut marked = true;
                if BasicBlock::loop_depth(top_block) == BasicBlock::loop_depth(block) {
                    let range_2 = BasicBlock::successors(top_block);
                    for successor in rt::values(
                        ZoneVector::<*mut BasicBlock>::begin(range_2),
                        ZoneVector::<*mut BasicBlock>::end(range_2),
                    ) {
                        if !Self::is_marked(this, successor) {
                            marked = false;
                            break;
                        }
                    }
                }
                if marked {
                    Self::mark_block(this, top_block);
                }
            }
            if DequeRecyclingZoneAllocator::<*mut BasicBlock>::empty(&raw const (*this).marking_queue.base) {
                break;
            }
        }
        // If the (common dominator) {block} is marked, we know that all paths from
        // {block} to the end contain at least one use of {node}, and hence there's
        // no point in splitting the {node} in this case.
        if Self::is_marked(this, block) {
            trace!(
                c"  not splitting #%d:%s, its common dominator id:%d is perfect\n".as_ptr(),
                Node::id(node),
                Operator::mnemonic(Node::op(node)),
                BasicBlock::id(block).to_int()
            );
            return block;
        }
        // Split {node} for uses according to the previously computed marking
        // closure. Every marking partition has a unique dominator, which get's a
        // copy of the {node} with the exception of the first partition, which get's
        // the {node} itself.
        rt::object!(dominators = ZoneMapNodePtrBasicBlock::construct((*(*this).scheduler).zone));
        let range_2 = Node::use_edges(node);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            'next: {
                let mut edge = begin_2.deref();
                if !Scheduler::is_live((*this).scheduler, edge.from()) {
                    break 'next;
                }
                let mut use_block = Self::get_block_for_use(this, edge);
                if use_block.is_null() {
                    break 'next;
                }
                while Self::is_marked(this, BasicBlock::dominator(use_block)) {
                    use_block = BasicBlock::dominator(use_block);
                }
                let use_node =
                    MapNodePtrBasicBlock::index(dominators as *mut MapNodePtrBasicBlock, &raw const use_block);
                if (*use_node).is_null() {
                    if MapNodePtrBasicBlock::size(dominators as *const MapNodePtrBasicBlock) == 1 {
                        // Place the {node} at {use_block}.
                        block = use_block;
                        *use_node = node;
                        trace!(
                            c"  pushing #%d:%s down to id:%d\n".as_ptr(),
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            BasicBlock::id(block).to_int()
                        );
                    } else {
                        // Place a copy of {node} at {use_block}.
                        *use_node = Self::clone_node(this, node);
                        trace!(
                            c"  cloning #%d:%s for id:%d\n".as_ptr(),
                            Node::id(*use_node),
                            Operator::mnemonic(Node::op(*use_node)),
                            BasicBlock::id(use_block).to_int()
                        );
                        QueueNodePtrZoneDeque::push(&raw mut (*(*this).scheduler).schedule_queue.base, use_node);
                    }
                }
                Edge::update_to(&raw mut edge, *use_node);
            }
            UseEdgesIterator::inc(&raw mut begin_2);
        }
        block
    }

    #[inline]
    pub unsafe fn get_hoist_block(this: *mut Self, block: *mut BasicBlock) -> *mut BasicBlock {
        if !SpecialRPONumberer::has_loop_blocks((*(*this).scheduler).special_rpo) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        if BasicBlock::is_loop_header(block) {
            return BasicBlock::dominator(block);
        }
        // We have to check to make sure that the {block} dominates all
        // of the outgoing blocks.  If it doesn't, then there is a path
        // out of the loop which does not execute this {block}, so we
        // can't hoist operations from this {block} out of the loop, as
        // that would introduce additional computations.
        let header_block = BasicBlock::loop_header(block);
        if !header_block.is_null() {
            let range = SpecialRPONumberer::get_outgoing_blocks((*(*this).scheduler).special_rpo, header_block);
            for outgoing_block in rt::values(
                ZoneVector::<*mut BasicBlock>::begin_const(range),
                ZoneVector::<*mut BasicBlock>::end_const(range),
            ) {
                if Scheduler::get_common_dominator((*this).scheduler, block, outgoing_block) != block {
                    return std::ptr::null_mut::<BasicBlock>();
                }
            }
            return BasicBlock::dominator(header_block);
        }
        std::ptr::null_mut::<BasicBlock>()
    }

    #[inline]
    pub unsafe fn get_common_dominator_of_uses(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        let mut block: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !Scheduler::is_live((*this).scheduler, edge.from()) {
                    break 'next;
                }
                let use_block = Self::get_block_for_use(this, edge);
                block = if block.is_null() {
                    use_block
                } else if use_block.is_null() {
                    block
                } else {
                    Scheduler::get_common_dominator((*this).scheduler, block, use_block)
                };
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        block
    }

    #[inline]
    pub unsafe fn find_predecessor_block(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        CFGBuilder::find_predecessor_block((*(*this).scheduler).control_flow_builder, node)
    }

    #[inline]
    pub unsafe fn get_block_for_use(this: *mut Self, edge: Edge) -> *mut BasicBlock {
        // TODO(titzer): ignore uses from dead nodes (not visited in prepare_uses()).
        // Dead uses only occur if the graph is not trimmed before scheduling.
        let use_ = edge.from();
        if IrOpcode::is_phi_opcode(Node::opcode(use_)) {
            // If the use is from a coupled (i.e. floating) phi, compute the common
            // dominator of its uses. This will not recurse more than one level.
            if matches!(Scheduler::get_placement((*this).scheduler, use_), SchedulerPlacement::Coupled) {
                trace!(
                    c"  inspecting uses of coupled #%d:%s\n".as_ptr(),
                    Node::id(use_),
                    Operator::mnemonic(Node::op(use_))
                );
                // TODO(titzer): reenable once above TODO is addressed.
                //        DCHECK_EQ(edge.to(), NodeProperties::get_control_input(use));
                return Self::get_common_dominator_of_uses(this, use_);
            }
            // If the use is from a fixed (i.e. non-floating) phi, we use the
            // predecessor block of the corresponding control input to the merge.
            if matches!(Scheduler::get_placement((*this).scheduler, use_), SchedulerPlacement::Fixed) {
                trace!(
                    c"  input@%d into a fixed phi #%d:%s\n".as_ptr(),
                    edge.index(),
                    Node::id(use_),
                    Operator::mnemonic(Node::op(use_))
                );
                let merge = NodeProperties::get_control_input(use_, 0);
                let input = NodeProperties::get_control_input(merge, edge.index());
                return Self::find_predecessor_block(this, input);
            }
        } else if IrOpcode::is_merge_opcode(Node::opcode(use_)) {
            // If the use is from a fixed (i.e. non-floating) merge, we use the
            // predecessor block of the current input to the merge.
            if matches!(Scheduler::get_placement((*this).scheduler, use_), SchedulerPlacement::Fixed) {
                trace!(
                    c"  input@%d into a fixed merge #%d:%s\n".as_ptr(),
                    edge.index(),
                    Node::id(use_),
                    Operator::mnemonic(Node::op(use_))
                );
                return Self::find_predecessor_block(this, edge.to());
            }
        }
        let result = Schedule::block((*this).schedule, use_);
        if result.is_null() {
            return std::ptr::null_mut::<BasicBlock>();
        }
        trace!(
            c"  must dominate use #%d:%s in id:%d\n".as_ptr(),
            Node::id(use_),
            Operator::mnemonic(Node::op(use_)),
            BasicBlock::id(result).to_int()
        );
        result
    }

    #[inline]
    pub unsafe fn schedule_floating_control(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Scheduler::fuse_floating_control((*this).scheduler, block, node);
    }

    #[inline]
    pub unsafe fn schedule_region(this: *mut Self, block: *mut BasicBlock, region_end: *mut Node) {
        // We only allow regions of instructions connected into a linear
        // effect chain. The only value allowed to be produced by a node
        // in the chain must be the value consumed by the finish_region node.

        // We schedule back to front; we first schedule finish_region.
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::FinishRegion, Node::opcode(region_end));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kFinishRegion == region_end->opcode()");
        Self::schedule_node(this, block, region_end);
        // Schedule the chain.
        let mut node = NodeProperties::get_effect_input(region_end, 0);
        while !matches!(Node::opcode(node), IrOpcodeValue::BeginRegion) {
            // The value output (if there is any) must be consumed
            // by the EndRegion node.
            Self::schedule_node(this, block, node);
            node = NodeProperties::get_effect_input(node, 0);
        }
        // Schedule the begin_region node.
        Self::schedule_node(this, block, node);
    }

    #[inline]
    pub unsafe fn schedule_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Schedule::plan_node((*this).schedule, block, node);
        let block_id = BasicBlock::id(block).to_size();
        if (*ZoneVector::<*mut ZoneVector<*mut Node>>::index(&raw mut (*(*this).scheduler).scheduled_nodes, block_id))
            .is_null()
        {
            *ZoneVector::<*mut ZoneVector<*mut Node>>::index(&raw mut (*(*this).scheduler).scheduled_nodes, block_id) =
                Zone::make::<ZoneVector<*mut Node>>((*this).zone, ZoneVector::<*mut Node>::new((*this).zone));
        }
        ZoneVector::<*mut Node>::push_back(
            *ZoneVector::<*mut ZoneVector<*mut Node>>::index(&raw mut (*(*this).scheduler).scheduled_nodes, block_id),
            &raw const node,
        );
        Scheduler::update_placement((*this).scheduler, node, SchedulerPlacement::Scheduled);
    }

    #[inline]
    pub unsafe fn clone_node(this: *mut Self, node: *mut Node) -> *mut Node {
        let input_count = Node::input_count(node);
        let coupled_control_edge = Scheduler::get_coupled_control_edge((*this).scheduler, node);
        let mut index: i32 = 0;
        while index < input_count {
            if ne_i32(&raw const index, &raw const coupled_control_edge) {
                let input = Node::input_at(node, index);
                Scheduler::increment_unscheduled_use_count((*this).scheduler, input, node);
            }
            index = index.wrapping_add(1);
        }
        let copy = TFGraph::clone_node((*(*this).scheduler).graph, node);
        trace!(c"clone #%d:%s -> #%d\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(copy));
        ZoneVector::<SchedulerData>::resize_with_value(
            &raw mut (*(*this).scheduler).node_data,
            Node::id(copy).wrapping_add(1) as usize,
            &Scheduler::default_scheduler_data((*this).scheduler),
        );
        *ZoneVector::<SchedulerData>::index(&raw mut (*(*this).scheduler).node_data, Node::id(copy) as usize) =
            *ZoneVector::<SchedulerData>::index(&raw mut (*(*this).scheduler).node_data, Node::id(node) as usize);
        copy
    }
}

impl rt::Destroy for ScheduleLateNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleLateNodeVisitor) { ScheduleLateNodeVisitor::destroy(this) }
}

impl Scheduler {
    pub unsafe fn schedule_late(this: *mut Self) {
        trace!(c"--- SCHEDULE LATE ------------------------------------------\n".as_ptr());
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            trace!(c"roots: ".as_ptr());
            for node in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*this).schedule_root_nodes),
                ZoneVector::<*mut Node>::end(&raw mut (*this).schedule_root_nodes),
            ) {
                trace!(c"#%d:%s ".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            }
            trace!(c"\n".as_ptr());
        }
        // Schedule: Places nodes in dominator block of all their uses.
        rt::object!(schedule_late_visitor = ScheduleLateNodeVisitor::construct((*this).zone, this));
        ScheduleLateNodeVisitor::run(schedule_late_visitor, &raw mut (*this).schedule_root_nodes);
    }

    // -----------------------------------------------------------------------------
    // Phase 6: Seal the final schedule.

    /// Phase 6: Seal the final schedule.
    pub unsafe fn seal_final_schedule(this: *mut Self) {
        trace!(c"--- SEAL FINAL SCHEDULE ------------------------------------\n".as_ptr());
        // Serialize the assembly order and reverse-post-order numbering.
        SpecialRPONumberer::serialize_rpo_into_schedule((*this).special_rpo);
        // Add collected nodes for basic blocks to their blocks in the right order.
        let mut block_num: i32 = 0;
        for nodes in rt::values(
            ZoneVector::<*mut ZoneVector<*mut Node>>::begin(&raw mut (*this).scheduled_nodes),
            ZoneVector::<*mut ZoneVector<*mut Node>>::end(&raw mut (*this).scheduled_nodes),
        ) {
            let id = BasicBlockId::from_int(block_num);
            block_num = block_num.wrapping_add(1);
            let block = Schedule::get_block_by_id((*this).schedule, id);
            if !nodes.is_null() {
                let range =
                    reversed::<*mut ZoneVector<*mut Node>, reverse_iterator<*mut *mut Node>, ZoneVector<*mut Node>>(
                        nodes,
                    );
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<*mut Node>(begin, end) {
                    let node = *begin.deref();
                    Schedule::add_node((*this).schedule, block, node);
                    reverse_iterator::<*mut *mut Node>::inc_3(&raw mut begin);
                }
            }
        }
    }

    // -----------------------------------------------------------------------------

    pub unsafe fn fuse_floating_control(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        trace!(c"--- FUSE FLOATING CONTROL ----------------------------------\n".as_ptr());
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const Schedule>(
                    shl::<StdoutStream, 38>(t.live(), rt::literal(b"Schedule before control flow fusion:\n\0")),
                    (*this).schedule,
                );
            }
        }
        // Iterate on phase 1: Build control-flow graph.
        CFGBuilder::run_with_block((*this).control_flow_builder, block, node);
        // Iterate on phase 2: Compute special RPO and dominator tree.
        SpecialRPONumberer::update_special_rpo((*this).special_rpo, block, Schedule::block((*this).schedule, node));
        // TODO(turbofan): Currently "iterate on" means "re-run". Fix that.
        let mut b = BasicBlock::rpo_next(block);
        while !b.is_null() {
            BasicBlock::set_dominator_depth(b, -1);
            BasicBlock::set_dominator(b, std::ptr::null_mut::<BasicBlock>());
            b = BasicBlock::rpo_next(b);
        }
        Self::propagate_immediate_dominators(BasicBlock::rpo_next(block));
        // Iterate on phase 4: Schedule nodes early.
        // TODO(turbofan): The following loop gathering the propagation roots is a
        // temporary solution and should be merged into the rest of the scheduler as
        // soon as the approach settled for all floating loops.
        rt::local!(
            propagation_roots =
                ZoneVector::<*mut Node>::construct_copy(&raw const (*(*this).control_flow_builder).control)
        );
        for control in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*(*this).control_flow_builder).control),
            ZoneVector::<*mut Node>::end(&raw mut (*(*this).control_flow_builder).control),
        ) {
            let range = Node::uses(control);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let use_ = begin.deref();
                if NodeProperties::is_phi(use_) && Self::is_live(this, use_) {
                    ZoneVector::<*mut Node>::push_back(propagation_roots, &raw const use_);
                }
                UsesConstIterator::inc(&raw mut begin);
            }
        }
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            trace!(c"propagation roots: ".as_ptr());
            for r in rt::values(
                ZoneVector::<*mut Node>::begin(propagation_roots),
                ZoneVector::<*mut Node>::end(propagation_roots),
            ) {
                trace!(c"#%d:%s ".as_ptr(), Node::id(r), Operator::mnemonic(Node::op(r)));
            }
            trace!(c"\n".as_ptr());
        }
        rt::scoped!(
            ScheduleEarlyNodeVisitor,
            schedule_early_visitor = ScheduleEarlyNodeVisitor::new((*this).zone, this)
        );
        ScheduleEarlyNodeVisitor::run(&raw mut schedule_early_visitor, propagation_roots);
        // Move previously planned nodes.
        // TODO(turbofan): Improve that by supporting bulk moves.
        ZoneVector::<*mut ZoneVector<*mut Node>>::resize(
            &raw mut (*this).scheduled_nodes,
            Schedule::basic_block_count((*this).schedule),
        );
        Self::move_planned_nodes(this, block, Schedule::block((*this).schedule, node));
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const Schedule>(
                    shl::<StdoutStream, 37>(t.live(), rt::literal(b"Schedule after control flow fusion:\n\0")),
                    (*this).schedule,
                );
            }
        }
    }

    pub unsafe fn move_planned_nodes(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        trace!(
            c"Move planned nodes from id:%d to id:%d\n".as_ptr(),
            BasicBlock::id(from).to_int(),
            BasicBlock::id(to).to_int()
        );
        let from_nodes = *ZoneVector::<*mut ZoneVector<*mut Node>>::index(
            &raw mut (*this).scheduled_nodes,
            BasicBlock::id(from).to_size(),
        );
        let to_nodes = *ZoneVector::<*mut ZoneVector<*mut Node>>::index(
            &raw mut (*this).scheduled_nodes,
            BasicBlock::id(to).to_size(),
        );
        if from_nodes.is_null() {
            return;
        }
        for node in rt::values(ZoneVector::<*mut Node>::begin(from_nodes), ZoneVector::<*mut Node>::end(from_nodes)) {
            Schedule::set_block_for_node((*this).schedule, to, node);
        }
        if !to_nodes.is_null() {
            ZoneVector::<*mut Node>::insert_ptr_2(
                to_nodes,
                ZoneVector::<*mut Node>::end(to_nodes),
                ZoneVector::<*mut Node>::begin(from_nodes),
                ZoneVector::<*mut Node>::end(from_nodes),
            );
            ZoneVector::<*mut Node>::clear(from_nodes);
        } else {
            swap_ref::<*mut ZoneVector<*mut Node>>(
                ZoneVector::<*mut ZoneVector<*mut Node>>::index(
                    &raw mut (*this).scheduled_nodes,
                    BasicBlock::id(from).to_size(),
                ),
                ZoneVector::<*mut ZoneVector<*mut Node>>::index(
                    &raw mut (*this).scheduled_nodes,
                    BasicBlock::id(to).to_size(),
                ),
            );
        }
    }
}
