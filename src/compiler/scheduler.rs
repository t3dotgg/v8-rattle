// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/scheduler.cc, src/compiler/scheduler.h

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{op_shl_StdoutStream_Schedule_0, op_shl_i8_array_ref};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_423b, __tree_iterator_8018, __tree_node_ebeb};
use crate::lib::__utility::pair::{pair, pair_const_i32_5ad5};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::deque::__Cr_deque_ed089;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_BasicBlock_ptr_1fcb, map_i32_324c, map_i32_7ec7};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::stack::stack_Node_ptr_ZoneDeque_Node_ptr;
use crate::opaque::__value_type_i32_47e8;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::BranchHintOf;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::node::{
    Edge, Node, Node_InputEdges, Node_InputEdges_iterator, Node_Inputs_const_iterator, Node_UseEdges_iterator,
    Node_Uses_const_iterator,
};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::__optional::comparison::op_ne_i32_i32_0;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneDeque, ZoneMap_BasicBlock_ptr_Node_ptr, ZoneMap_i32_e2e8, ZoneQueue, ZoneStack, ZoneVector,
    ZoneVector_pair_BasicBlock_ptr_usize, internal_ZoneMap_b5bd3,
};

impl Scheduler {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        graph: *mut TFGraph,
        schedule: *mut Schedule,
        flags: Flags<u32>,
        node_count_hint: usize,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) {
        (*this).zone_ = zone;
        (*this).graph_ = graph;
        (*this).schedule_ = schedule;
        (*this).flags_ = flags;
        (*this).scheduled_nodes_ = ZoneVector::<*mut ZoneVector<*mut Node>>::new(zone);
        (*this).schedule_root_nodes_ = ZoneVector::<*mut Node>::new(zone);
        (*this).schedule_queue_ = ZoneQueue::<*mut Node>::new(zone);
        (*this).node_data_ = ZoneVector::<Scheduler_SchedulerData>::new(zone);
        (*this).tick_counter_ = tick_counter;
        (*this).profile_data_ = profile_data;
        ZoneMap_i32_e2e8::ctor(&raw mut (*this).common_dominator_cache_, zone);
        ZoneVector::<Scheduler_SchedulerData>::internal_reserve_usize_5e1d3(
            &raw mut (*this).node_data_,
            node_count_hint,
        );
        ZoneVector::<Scheduler_SchedulerData>::resize_T(
            &raw mut (*this).node_data_,
            TFGraph::NodeCount(graph),
            &Self::DefaultSchedulerData(this),
        );
    }

    /// The complete scheduling algorithm. Creates a new schedule and places all
    /// nodes from the graph into it.
    pub unsafe fn ComputeSchedule(
        zone: *mut Zone,
        graph: *mut TFGraph,
        flags: Flags<u32>,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) -> *mut Schedule {
        let schedule_zone: *mut Zone =
            if base_op_and_T_T_26ac5(flags, Self::kTempSchedule).to_u32() != 0 { zone } else { TFGraph::zone(graph) };
        // Reserve 10% more space for nodes if node splitting is enabled to try to
        // avoid resizing the vector since that would triple its zone memory usage.
        let node_hint_multiplier =
            if base_op_and_T_T_26ac5(flags, Self::kSplitNodes).to_u32() != 0 { 1.1f64 } else { 1.0f64 } as f32;
        let node_count_hint: usize = rt::f32_to_usize(node_hint_multiplier * TFGraph::NodeCount(graph) as f32);
        let schedule = Zone::New_Schedule(schedule_zone, schedule_zone, node_count_hint);
        rt::local!(scheduler, Self);
        Self::ctor(scheduler, zone, graph, schedule, flags, node_count_hint, tick_counter, profile_data);
        let _scheduler = rt::guard(scheduler);
        Self::BuildCFG(scheduler);
        Self::ComputeSpecialRPONumbering(scheduler);
        Self::GenerateDominatorTree(scheduler);
        Self::PrepareUses(scheduler);
        Self::ScheduleEarly(scheduler);
        Self::ScheduleLate(scheduler);
        Self::SealFinalSchedule(scheduler);
        schedule
    }

    #[inline]
    pub unsafe fn DefaultSchedulerData(this: *mut Self) -> Scheduler_SchedulerData {
        let def = Scheduler_SchedulerData {
            minimum_block_: Schedule::start((*this).schedule_),
            unscheduled_count_: 0,
            placement_: Self::kUnknown,
        };
        def
    }

    #[inline]
    pub unsafe fn GetData(this: *mut Self, node: *mut Node) -> *mut Scheduler_SchedulerData {
        ZoneVector::<Scheduler_SchedulerData>::op_index(&raw mut (*this).node_data_, Node::id(node) as usize)
    }

    pub unsafe fn InitializePlacement(this: *mut Self, node: *mut Node) -> Scheduler_Placement {
        let data = Self::GetData(this, node);
        if (*data).placement_ == Self::kFixed {
            // Nothing to do for control nodes that have been already fixed in
            // the schedule.
            return (*data).placement_;
        }
        match Node::opcode(node) {
            IrOpcode::kParameter | IrOpcode::kOsrValue => {
                // Parameters and OSR values are always fixed to the start block.
                (*data).placement_ = Self::kFixed;
            }
            IrOpcode::kPhi | IrOpcode::kEffectPhi => {
                // Phis and effect phis are fixed if their control inputs are, whereas
                // otherwise they are coupled to a floating control node.
                let p = Self::GetPlacement(this, NodeProperties::GetControlInput(node, 0));
                (*data).placement_ = if p == Self::kFixed { Self::kFixed } else { Self::kCoupled };
            }
            _ => {
                // Control nodes that were not control-reachable from end may float.
                (*data).placement_ = Self::kSchedulable;
            }
        }
        (*data).placement_
    }

    pub unsafe fn GetPlacement(this: *mut Self, node: *mut Node) -> Scheduler_Placement {
        (*Self::GetData(this, node)).placement_
    }

    pub unsafe fn IsLive(this: *mut Self, node: *mut Node) -> bool { Self::GetPlacement(this, node) != Self::kUnknown }

    pub unsafe fn UpdatePlacement(this: *mut Self, node: *mut Node, placement: Scheduler_Placement) {
        let data = Self::GetData(this, node);
        if (*data).placement_ == Self::kUnknown {
            // We only update control nodes from {kUnknown} to {kFixed}.  Ideally, we
            // should check that {node} is a control node (including exceptional calls),
            // but that is expensive.
            (*data).placement_ = placement;
            return;
        }
        match Node::opcode(node) {
            IrOpcode::kParameter => {
                // Parameters are fixed once and for all.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kPhi | IrOpcode::kEffectPhi => {
                // Phis and effect phis are coupled to their respective blocks.
                let control = NodeProperties::GetControlInput(node, 0);
                let block = Schedule::block((*this).schedule_, control);
                Schedule::AddNode((*this).schedule_, block, node);
            }
            IrOpcode::kStart
            | IrOpcode::kLoop
            | IrOpcode::kBranch
            | IrOpcode::kSwitch
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfSuccess
            | IrOpcode::kIfException
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kMerge
            | IrOpcode::kDeoptimize
            | IrOpcode::kDeoptimizeIf
            | IrOpcode::kDeoptimizeUnless
            | IrOpcode::kAssert
            | IrOpcode::kTrapIf
            | IrOpcode::kTrapUnless
            | IrOpcode::kReturn
            | IrOpcode::kTailCall
            | IrOpcode::kTerminate
            | IrOpcode::kThrow
            | IrOpcode::kEnd => {
                // Control nodes force coupled uses to be placed.
                let range_1 = Node::uses(node);
                let mut begin_1 = range_1.begin();
                let end_1 = range_1.end();
                while begin_1.op_ne(end_1) {
                    let use_ = begin_1.op_deref();
                    if Self::GetPlacement(this, use_) == Self::kCoupled {
                        Self::UpdatePlacement(this, use_, placement);
                    }
                    Node_Uses_const_iterator::op_inc(&raw mut begin_1);
                }
            }
            _ => {}
        }
        // Reduce the use count of the node's inputs to potentially make them
        // schedulable. If all the uses of a node have been scheduled, then the node
        // itself can be scheduled.
        let coupled_control_edge = Self::GetCoupledControlEdge(this, node);
        let range_2 = Node::input_edges(node);
        let mut begin_2 = Node_InputEdges::begin(&raw const range_2);
        let end_2 = Node_InputEdges::end(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let edge = begin_2.op_deref();
            if op_ne_i32_i32_0(&edge.index(), &raw const coupled_control_edge) {
                Self::DecrementUnscheduledUseCount(this, edge.to(), node);
            }
            Node_InputEdges_iterator::op_inc(&raw mut begin_2);
        }
        (*data).placement_ = placement;
    }

    /// If the node is coupled, returns the coupled control edge index.
    #[inline]
    pub unsafe fn GetCoupledControlEdge(this: *mut Self, node: *mut Node) -> __Cr_optional_15d95<i32> {
        if Self::GetPlacement(this, node) == Self::kCoupled {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(NodeProperties::FirstControlIndex(node));
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }

    pub unsafe fn IncrementUnscheduledUseCount(this: *mut Self, mut node: *mut Node, from: *mut Node) {
        // Tracking use counts for fixed nodes is useless.
        if Self::GetPlacement(this, node) == Self::kFixed {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if Self::GetPlacement(this, node) == Self::kCoupled {
            node = NodeProperties::GetControlInput(node, 0);
        }
        let p_1 = &raw mut (*Self::GetData(this, node)).unscheduled_count_;
        *p_1 = (*p_1).wrapping_add(1);
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"  Use count of #%d:%s (used by #%d:%s)++ = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(from),
                        Operator::mnemonic(Node::op(from)),
                        (*Self::GetData(this, node)).unscheduled_count_
                    ),
                );
            }
        }
    }

    pub unsafe fn DecrementUnscheduledUseCount(this: *mut Self, mut node: *mut Node, from: *mut Node) {
        // Tracking use counts for fixed nodes is useless.
        if Self::GetPlacement(this, node) == Self::kFixed {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if Self::GetPlacement(this, node) == Self::kCoupled {
            node = NodeProperties::GetControlInput(node, 0);
        }
        let p_1 = &raw mut (*Self::GetData(this, node)).unscheduled_count_;
        *p_1 = (*p_1).wrapping_sub(1);
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"  Use count of #%d:%s (used by #%d:%s)-- = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(from),
                        Operator::mnemonic(Node::op(from)),
                        (*Self::GetData(this, node)).unscheduled_count_
                    ),
                );
            }
        }
        if (*Self::GetData(this, node)).unscheduled_count_ == 0 {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"    newly eligible #%d:%s\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                );
            }
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(
                &raw mut (*this).schedule_queue_.base,
                &raw const node,
            );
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
    pub zone_: *mut Zone,
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    /// Mark indicating whether node is queued.
    pub queued_: NodeMarker<bool>,
    /// Queue used for breadth-first traversal.
    pub queue_: ZoneQueue<*mut Node>,
    /// List of encountered control nodes.
    pub control_: ZoneVector<*mut Node>,
    /// Component single-entry node.
    pub component_entry_: *mut Node,
    /// Component single-entry block.
    pub component_start_: *mut BasicBlock,
    /// Component single-exit block.
    pub component_end_: *mut BasicBlock,
}

impl CFGBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone_ = zone;
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*scheduler).schedule_;
        NodeMarker::<bool>::ctor(&raw mut (*this).queued_, (*scheduler).graph_, 2);
        (*this).queue_ = ZoneQueue::<*mut Node>::new(zone);
        (*this).control_ = ZoneVector::<*mut Node>::new(zone);
        (*this).component_entry_ = std::ptr::null_mut::<Node>();
        (*this).component_start_ = std::ptr::null_mut::<BasicBlock>();
        (*this).component_end_ = std::ptr::null_mut::<BasicBlock>();
    }

    /// Run the control flow graph construction algorithm by walking the graph
    /// backwards from end through control edges, building and connecting the
    /// basic blocks for control nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Self::ResetDataStructures(this);
        Self::Queue(this, TFGraph::end((*(*this).scheduler_).graph_));
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).queue_.base) {
            // Breadth-first backwards traversal.
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut (*this).queue_.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).queue_.base);
            let max = NodeProperties::PastControlIndex(node);
            let mut i = NodeProperties::FirstControlIndex(node);
            while i < max {
                Self::Queue(this, Node::InputAt(node, i));
                i = i.wrapping_add(1);
            }
        }
        let mut i = ZoneVector::<*mut Node>::begin(&raw mut (*this).control_);
        while i != ZoneVector::<*mut Node>::end(&raw mut (*this).control_) {
            Self::ConnectBlocks(this, *i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    /// Run the control flow graph construction for a minimal control-connected
    /// component ending in {exit} and merge that component into an existing
    /// control flow graph at the bottom of {block}.
    #[inline]
    pub unsafe fn Run_BasicBlock_ptr(this: *mut Self, block: *mut BasicBlock, exit: *mut Node) {
        Self::ResetDataStructures(this);
        Self::Queue(this, exit);
        (*this).component_entry_ = std::ptr::null_mut::<Node>();
        (*this).component_start_ = block;
        (*this).component_end_ = Schedule::block((*this).schedule_, exit);
        ControlEquivalence::Run((*(*this).scheduler_).equivalence_, exit);
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).queue_.base) {
            // Breadth-first backwards traversal.
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut (*this).queue_.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).queue_.base);
            // Use control dependence equivalence to find a canonical single-entry
            // single-exit region that makes up a minimal component to be scheduled.
            if Self::IsSingleEntrySingleExitRegion(this, node, exit) {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"Found SESE at #%d:%s\n".as_ptr(),
                        rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                    );
                }
                (*this).component_entry_ = node;
                continue;
            }
            let max = NodeProperties::PastControlIndex(node);
            let mut i = NodeProperties::FirstControlIndex(node);
            while i < max {
                Self::Queue(this, Node::InputAt(node, i));
                i = i.wrapping_add(1);
            }
        }
        let mut i = ZoneVector::<*mut Node>::begin(&raw mut (*this).control_);
        while i != ZoneVector::<*mut Node>::end(&raw mut (*this).control_) {
            Self::ConnectBlocks(this, *i); // Connect block to its predecessor/successors.
            i = i.add(1);
        }
    }

    #[inline]
    pub unsafe fn FixNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Schedule::AddNode((*this).schedule_, block, node);
        Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
    }

    #[inline]
    pub unsafe fn Queue(this: *mut Self, node: *mut Node) {
        // Mark the connected control nodes as they are queued.
        if !NodeMarker::<bool>::compiler_Get_Node_ptr_4777c(&raw mut (*this).queued_, node) {
            Self::BuildBlocks(this, node);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut (*this).queue_.base, &raw const node);
            NodeMarker::<bool>::Set(&raw mut (*this).queued_, node, true);
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).control_, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn BuildBlocks(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcode::kEnd => {
                Self::FixNode(this, Schedule::end((*this).schedule_), node);
            }
            IrOpcode::kStart => {
                Self::FixNode(this, Schedule::start((*this).schedule_), node);
            }
            IrOpcode::kLoop | IrOpcode::kMerge => {
                Self::BuildBlockForNode(this, node);
            }
            IrOpcode::kTerminate => {
                // Put Terminate in the loop to which it refers.
                let loop_ = NodeProperties::GetControlInput(node, 0);
                let block = Self::BuildBlockForNode(this, loop_);
                Self::FixNode(this, block, node);
            }
            IrOpcode::kBranch | IrOpcode::kSwitch => {
                Self::BuildBlocksForSuccessors(this, node);
            }
            // JS opcodes are just like calls => fall through.
            IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToNumber
            | IrOpcode::kJSToNumberConvertBigInt
            | IrOpcode::kJSToBigInt
            | IrOpcode::kJSToBigIntConvertNumber
            | IrOpcode::kJSToNumeric
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSStackCheck
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger
            | IrOpcode::kCall
            | IrOpcode::kFastApiCall
            | IrOpcode::kStringToLowerCaseIntl
            | IrOpcode::kStringToUpperCaseIntl
            | IrOpcode::kStringLocaleCompareIntl
            | IrOpcode::kLoadDictionaryField => {
                if NodeProperties::IsExceptionalCall(node, std::ptr::null_mut::<*mut Node>()) {
                    Self::BuildBlocksForSuccessors(this, node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn ConnectBlocks(this: *mut Self, node: *mut Node) {
        match Node::opcode(node) {
            IrOpcode::kLoop | IrOpcode::kMerge => {
                Self::ConnectMerge(this, node);
            }
            IrOpcode::kBranch => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectBranch(this, node);
            }
            IrOpcode::kSwitch => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectSwitch(this, node);
            }
            IrOpcode::kDeoptimize => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectDeoptimize(this, node);
            }
            IrOpcode::kTailCall => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectTailCall(this, node);
            }
            IrOpcode::kReturn => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectReturn(this, node);
            }
            IrOpcode::kThrow => {
                Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                Self::ConnectThrow(this, node);
            }
            // JS opcodes are just like calls => fall through.
            IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToNumber
            | IrOpcode::kJSToNumberConvertBigInt
            | IrOpcode::kJSToBigInt
            | IrOpcode::kJSToBigIntConvertNumber
            | IrOpcode::kJSToNumeric
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSStackCheck
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger
            | IrOpcode::kCall
            | IrOpcode::kFastApiCall
            | IrOpcode::kStringToLowerCaseIntl
            | IrOpcode::kStringToUpperCaseIntl
            | IrOpcode::kStringLocaleCompareIntl
            | IrOpcode::kLoadDictionaryField => {
                if NodeProperties::IsExceptionalCall(node, std::ptr::null_mut::<*mut Node>()) {
                    Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kFixed);
                    Self::ConnectCall(this, node);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn BuildBlockForNode(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        let mut block = Schedule::block((*this).schedule_, node);
        if block.is_null() {
            block = Schedule::NewBasicBlock((*this).schedule_);
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"Create block id:%d for #%d:%s\n".as_ptr(),
                    rt::va!(BasicBlock::id(block).ToInt(), Node::id(node), Operator::mnemonic(Node::op(node))),
                );
            }
            Self::FixNode(this, block, node);
        }
        block
    }

    #[inline]
    pub unsafe fn BuildBlocksForSuccessors(this: *mut Self, node: *mut Node) {
        let successor_cnt = Operator::ControlOutputCount(Node::op(node)) as usize;
        let successors = Zone::AllocateArray::<*mut Node>((*this).zone_, successor_cnt);
        NodeProperties::CollectControlProjections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            Self::BuildBlockForNode(this, *successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn CollectSuccessorBlocks(
        this: *mut Self,
        node: *mut Node,
        successor_blocks: *mut *mut BasicBlock,
        successor_cnt: usize,
    ) {
        let successors = successor_blocks as *mut *mut Node;
        NodeProperties::CollectControlProjections(node, successors, successor_cnt);
        for index in 0..successor_cnt {
            *successor_blocks.add(index) = Schedule::block((*this).schedule_, *successors.add(index));
        }
    }

    #[inline]
    pub unsafe fn FindPredecessorBlock(this: *mut Self, mut node: *mut Node) -> *mut BasicBlock {
        let mut predecessor_block: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
        loop {
            predecessor_block = Schedule::block((*this).schedule_, node);
            if !predecessor_block.is_null() {
                break;
            }
            node = NodeProperties::GetControlInput(node, 0);
        }
        predecessor_block
    }

    #[inline]
    pub unsafe fn ConnectCall(this: *mut Self, call: *mut Node) {
        let mut successor_blocks = rt::room!([*mut BasicBlock; 2]);
        Self::CollectSuccessorBlocks(
            this,
            call,
            &raw mut successor_blocks as *mut *mut BasicBlock,
            rt::len(&raw const successor_blocks),
        );
        // Consider the exception continuation to be deferred.
        BasicBlock::set_deferred(successor_blocks[1], true);
        let call_control = NodeProperties::GetControlInput(call, 0);
        let call_block = Self::FindPredecessorBlock(this, call_control);
        Self::TraceConnect(this, call, call_block, successor_blocks[0]);
        Self::TraceConnect(this, call, call_block, successor_blocks[1]);
        Schedule::AddCall((*this).schedule_, call_block, call, successor_blocks[0], successor_blocks[1]);
    }

    #[inline]
    pub unsafe fn ConnectBranch(this: *mut Self, branch: *mut Node) {
        let mut successor_blocks = rt::room!([*mut BasicBlock; 2]);
        Self::CollectSuccessorBlocks(
            this,
            branch,
            &raw mut successor_blocks as *mut *mut BasicBlock,
            rt::len(&raw const successor_blocks),
        );
        let mut hint_from_profile = branch_hint::kNone;
        let profile_data = Scheduler::profile_data((*this).scheduler_);
        if !profile_data.is_null() {
            hint_from_profile = ProfileDataFromFile::GetHint(
                profile_data,
                BasicBlock::id(successor_blocks[0]).ToSize(),
                BasicBlock::id(successor_blocks[1]).ToSize(),
            );
        }
        // Consider branch hints.
        match hint_from_profile {
            branch_hint::kNone => match BranchHintOf(Node::op(branch)) {
                branch_hint::kNone => {}
                branch_hint::kTrue => {
                    BasicBlock::set_deferred(successor_blocks[1], true);
                }
                branch_hint::kFalse => {
                    BasicBlock::set_deferred(successor_blocks[0], true);
                }
                _ => {}
            },
            branch_hint::kTrue => {
                BasicBlock::set_deferred(successor_blocks[1], true);
            }
            branch_hint::kFalse => {
                BasicBlock::set_deferred(successor_blocks[0], true);
            }
            _ => {}
        }
        if branch == (*this).component_entry_ {
            Self::TraceConnect(this, branch, (*this).component_start_, successor_blocks[0]);
            Self::TraceConnect(this, branch, (*this).component_start_, successor_blocks[1]);
            Schedule::InsertBranch(
                (*this).schedule_,
                (*this).component_start_,
                (*this).component_end_,
                branch,
                successor_blocks[0],
                successor_blocks[1],
            );
        } else {
            let branch_control = NodeProperties::GetControlInput(branch, 0);
            let branch_block = Self::FindPredecessorBlock(this, branch_control);
            Self::TraceConnect(this, branch, branch_block, successor_blocks[0]);
            Self::TraceConnect(this, branch, branch_block, successor_blocks[1]);
            Schedule::AddBranch((*this).schedule_, branch_block, branch, successor_blocks[0], successor_blocks[1]);
        }
    }

    #[inline]
    pub unsafe fn ConnectSwitch(this: *mut Self, sw: *mut Node) {
        let successor_count = Operator::ControlOutputCount(Node::op(sw)) as usize;
        let successor_blocks = Zone::AllocateArray::<*mut BasicBlock>((*this).zone_, successor_count);
        Self::CollectSuccessorBlocks(this, sw, successor_blocks, successor_count);
        if sw == (*this).component_entry_ {
            for index in 0..successor_count {
                Self::TraceConnect(this, sw, (*this).component_start_, *successor_blocks.add(index));
            }
            Schedule::InsertSwitch(
                (*this).schedule_,
                (*this).component_start_,
                (*this).component_end_,
                sw,
                successor_blocks,
                successor_count,
            );
        } else {
            let switch_control = NodeProperties::GetControlInput(sw, 0);
            let switch_block = Self::FindPredecessorBlock(this, switch_control);
            for index in 0..successor_count {
                Self::TraceConnect(this, sw, switch_block, *successor_blocks.add(index));
            }
            Schedule::AddSwitch((*this).schedule_, switch_block, sw, successor_blocks, successor_count);
        }
        for index in 0..successor_count {
            if BranchHintOf(Node::op(*BasicBlock::front(*successor_blocks.add(index)))) == branch_hint::kFalse {
                BasicBlock::set_deferred(*successor_blocks.add(index), true);
            }
        }
    }

    #[inline]
    pub unsafe fn ConnectMerge(this: *mut Self, merge: *mut Node) {
        // Don't connect the special merge at the end to its predecessors.
        if Self::IsFinalMerge(this, merge) {
            return;
        }
        let block = Schedule::block((*this).schedule_, merge);
        // For all of the merge's control inputs, add a goto at the end to the
        // merge's basic block.
        let range_1 = Node::inputs(merge);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let input = begin_1.op_deref();
            let predecessor_block = Self::FindPredecessorBlock(this, input);
            Self::TraceConnect(this, merge, predecessor_block, block);
            Schedule::AddGoto((*this).schedule_, predecessor_block, block);
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ConnectTailCall(this: *mut Self, call: *mut Node) {
        let call_control = NodeProperties::GetControlInput(call, 0);
        let call_block = Self::FindPredecessorBlock(this, call_control);
        Self::TraceConnect(this, call, call_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::AddTailCall((*this).schedule_, call_block, call);
    }

    #[inline]
    pub unsafe fn ConnectReturn(this: *mut Self, ret_: *mut Node) {
        let return_control = NodeProperties::GetControlInput(ret_, 0);
        let return_block = Self::FindPredecessorBlock(this, return_control);
        Self::TraceConnect(this, ret_, return_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::AddReturn((*this).schedule_, return_block, ret_);
    }

    #[inline]
    pub unsafe fn ConnectDeoptimize(this: *mut Self, deopt: *mut Node) {
        let deoptimize_control = NodeProperties::GetControlInput(deopt, 0);
        let deoptimize_block = Self::FindPredecessorBlock(this, deoptimize_control);
        Self::TraceConnect(this, deopt, deoptimize_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::AddDeoptimize((*this).schedule_, deoptimize_block, deopt);
    }

    #[inline]
    pub unsafe fn ConnectThrow(this: *mut Self, thr: *mut Node) {
        let throw_control = NodeProperties::GetControlInput(thr, 0);
        let throw_block = Self::FindPredecessorBlock(this, throw_control);
        Self::TraceConnect(this, thr, throw_block, std::ptr::null_mut::<BasicBlock>());
        Schedule::AddThrow((*this).schedule_, throw_block, thr);
    }

    #[inline]
    pub unsafe fn TraceConnect(this: *mut Self, node: *mut Node, block: *mut BasicBlock, succ: *mut BasicBlock) {
        if succ.is_null() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"Connect #%d:%s, id:%d -> end\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), BasicBlock::id(block).ToInt()),
                );
            }
        } else if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"Connect #%d:%s, id:%d -> id:%d\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::id(block).ToInt(),
                    BasicBlock::id(succ).ToInt()
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IsFinalMerge(this: *mut Self, node: *mut Node) -> bool {
        Node::opcode(node) == IrOpcode::kMerge && node == Node::InputAt(TFGraph::end((*(*this).scheduler_).graph_), 0)
    }

    #[inline]
    pub unsafe fn IsSingleEntrySingleExitRegion(this: *const Self, entry: *mut Node, exit: *mut Node) -> bool {
        let entry_class = ControlEquivalence::ClassOf((*(*this).scheduler_).equivalence_, entry);
        let exit_class = ControlEquivalence::ClassOf((*(*this).scheduler_).equivalence_, exit);
        entry != exit && entry_class == exit_class
    }

    #[inline]
    pub unsafe fn ResetDataStructures(this: *mut Self) {
        ZoneVector::<*mut Node>::internal_clear_b4641(&raw mut (*this).control_);
    }
}

impl Scheduler {
    pub unsafe fn BuildCFG(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- CREATING CFG -------------------------------------------\n".as_ptr(), rt::va!());
        }
        // Instantiate a new control equivalence algorithm for the graph.
        (*this).equivalence_ = Zone::internal_New_T_102_41a51::<ControlEquivalence>(
            (*this).zone_,
            ControlEquivalence::new((*this).zone_, (*this).graph_),
        );
        // Build a control-flow graph for the main control-connected component that
        // is being spanned by the graph's start and end nodes.
        (*this).control_flow_builder_ = Zone::New_CFGBuilder((*this).zone_, (*this).zone_, this);
        CFGBuilder::Run((*this).control_flow_builder_);
        // Initialize per-block data.
        // Reserve an extra 10% to avoid resizing vector when fusing floating control.
        ZoneVector::<*mut ZoneVector<*mut Node>>::internal_reserve_usize_5e1d3(
            &raw mut (*this).scheduled_nodes_,
            rt::f64_to_usize(Schedule::BasicBlockCount((*this).schedule_) as f64 * 1.1),
        );
        ZoneVector::<*mut ZoneVector<*mut Node>>::internal_resize_usize_c82b9(
            &raw mut (*this).scheduled_nodes_,
            Schedule::BasicBlockCount((*this).schedule_),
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
    pub zone_: *mut Zone,
    pub schedule_: *mut Schedule,
    pub order_: *mut BasicBlock,
    pub beyond_end_: *mut BasicBlock,
    pub loops_: ZoneVector<SpecialRPONumberer_LoopInfo>,
    pub backedges_: ZoneVector_pair_BasicBlock_ptr_usize,
    pub stack_: ZoneVector<SpecialRPONumberer_SpecialRPOStackFrame>,
    pub previous_block_count_: usize,
    pub empty_: ZoneVector<*mut BasicBlock>,
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, schedule: *mut Schedule) {
        (*this).zone_ = zone;
        (*this).schedule_ = schedule;
        (*this).order_ = std::ptr::null_mut::<BasicBlock>();
        (*this).beyond_end_ = std::ptr::null_mut::<BasicBlock>();
        (*this).loops_ = ZoneVector::<SpecialRPONumberer_LoopInfo>::new(zone);
        (*this).backedges_ = ZoneVector_pair_BasicBlock_ptr_usize::new(zone);
        (*this).stack_ = ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::new(zone);
        (*this).previous_block_count_ = 0;
        (*this).empty_ = ZoneVector::<*mut BasicBlock>::internal_new_usize_Zone_ptr_b8ab7(0, zone);
    }

    /// Computes the special reverse-post-order for the main control flow graph,
    /// that is for the graph spanned between the schedule's start and end blocks.
    #[inline]
    pub unsafe fn ComputeSpecialRPO(this: *mut Self) {
        Self::ComputeAndInsertSpecialRPO(this, Schedule::start((*this).schedule_), Schedule::end((*this).schedule_));
    }

    /// Computes the special reverse-post-order for a partial control flow graph,
    /// that is for the graph spanned between the given {entry} and {end} blocks,
    /// then updates the existing ordering with this new information.
    #[inline]
    pub unsafe fn UpdateSpecialRPO(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        Self::ComputeAndInsertSpecialRPO(this, entry, end);
    }

    /// Serialize the previously computed order as a special reverse-post-order
    /// numbering for basic blocks into the final schedule.
    #[inline]
    pub unsafe fn SerializeRPOIntoSchedule(this: *mut Self) {
        let mut number: i32 = 0;
        let mut b = (*this).order_;
        while !b.is_null() {
            BasicBlock::set_rpo_number(b, number);
            number = number.wrapping_add(1);
            ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
                Schedule::rpo_order((*this).schedule_),
                &raw const b,
            );
            b = BasicBlock::rpo_next(b);
        }
        BasicBlock::set_rpo_number(Self::BeyondEndSentinel(this), number);
    }

    #[inline]
    pub unsafe fn GetOutgoingBlocks(this: *mut Self, block: *mut BasicBlock) -> *const ZoneVector<*mut BasicBlock> {
        if Self::HasLoopNumber(block) {
            let loop_ = ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                &raw mut (*this).loops_,
                Self::GetLoopNumber(block) as usize,
            ) as *const SpecialRPONumberer_LoopInfo;
            if !(*loop_).outgoing.is_null() {
                return (*loop_).outgoing;
            }
        }
        &raw const (*this).empty_
    }

    #[inline]
    pub unsafe fn HasLoopBlocks(this: *const Self) -> bool {
        !ZoneVector::<SpecialRPONumberer_LoopInfo>::empty(&raw const (*this).loops_)
    }

    /// Numbering for BasicBlock::rpo_number for this block traversal:
    pub const kBlockOnStack: i32 = -2;

    pub const kBlockVisited1: i32 = -3;

    pub const kBlockVisited2: i32 = -4;

    pub const kBlockUnvisited1: i32 = -1;

    pub const kBlockUnvisited2: i32 = Self::kBlockVisited1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumberer_SpecialRPOStackFrame {
    pub block: *mut BasicBlock,
    pub index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumberer_LoopInfo {
    pub header: *mut BasicBlock,
    pub outgoing: *mut ZoneVector<*mut BasicBlock>,
    pub members: *mut BitVector,
    pub prev: *mut SpecialRPONumberer_LoopInfo,
    pub end: *mut BasicBlock,
    pub start: *mut BasicBlock,
}

impl SpecialRPONumberer_LoopInfo {
    #[inline]
    pub unsafe fn AddOutgoing(this: *mut Self, zone: *mut Zone, block: *mut BasicBlock) {
        if (*this).outgoing.is_null() {
            (*this).outgoing = Zone::internal_New_T_102_41a51::<ZoneVector<*mut BasicBlock>>(
                zone,
                ZoneVector::<*mut BasicBlock>::new(zone),
            );
        }
        ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf((*this).outgoing, &raw const block);
    }
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn Push(this: *mut Self, depth: i32, child: *mut BasicBlock, unvisited: i32) -> i32 {
        if BasicBlock::rpo_number(child) == unvisited {
            (*ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(
                &raw mut (*this).stack_,
                depth as usize,
            ))
            .block = child;
            (*ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(
                &raw mut (*this).stack_,
                depth as usize,
            ))
            .index = 0;
            BasicBlock::set_rpo_number(child, Self::kBlockOnStack);
            return depth.wrapping_add(1);
        }
        depth
    }

    #[inline]
    pub unsafe fn PushFront(this: *mut Self, head: *mut BasicBlock, block: *mut BasicBlock) -> *mut BasicBlock {
        BasicBlock::set_rpo_next(block, head);
        block
    }

    #[inline]
    pub unsafe fn GetLoopNumber(block: *mut BasicBlock) -> i32 { BasicBlock::loop_number(block) }

    #[inline]
    pub unsafe fn SetLoopNumber(block: *mut BasicBlock, loop_number: i32) {
        BasicBlock::set_loop_number(block, loop_number);
    }

    #[inline]
    pub unsafe fn HasLoopNumber(block: *mut BasicBlock) -> bool { BasicBlock::loop_number(block) >= 0 }

    /// We only need this special sentinel because some tests use the schedule's
    /// end block in actual control flow (e.g. with end having successors).
    #[inline]
    pub unsafe fn BeyondEndSentinel(this: *mut Self) -> *mut BasicBlock {
        if (*this).beyond_end_.is_null() {
            let id = BasicBlock_Id::FromInt(-1);
            (*this).beyond_end_ =
                Zone::New_BasicBlock(Schedule::zone((*this).schedule_), Schedule::zone((*this).schedule_), id);
        }
        (*this).beyond_end_
    }

    /// Compute special RPO for the control flow graph between {entry} and {end},
    /// mutating any existing order so that the result is still valid.
    #[inline]
    pub unsafe fn ComputeAndInsertSpecialRPO(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        // RPO should not have been serialized for this schedule yet.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Self::kBlockUnvisited1,
            BasicBlock::loop_number(Schedule::start((*this).schedule_)),
        );
        rt::check!(_cmp, V8_Fatal, c"kBlockUnvisited1 == schedule_->start()->loop_number()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Self::kBlockUnvisited1,
            BasicBlock::rpo_number(Schedule::start((*this).schedule_)),
        );
        rt::check!(_cmp, V8_Fatal, c"kBlockUnvisited1 == schedule_->start()->rpo_number()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order((*this).schedule_)) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(schedule_->rpo_order()->size())");
        // Find correct insertion point within existing order.
        let insertion_point = BasicBlock::rpo_next(entry);
        let mut order = insertion_point;
        // Perform an iterative RPO traversal using an explicit stack,
        // recording backedges that form cycles. O(|B|).
        ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::internal_resize_usize_135c5(
            &raw mut (*this).stack_,
            Schedule::BasicBlockCount((*this).schedule_).wrapping_sub((*this).previous_block_count_),
        );
        (*this).previous_block_count_ = Schedule::BasicBlockCount((*this).schedule_);
        let mut stack_depth = Self::Push(this, 0, entry, Self::kBlockUnvisited1);
        let mut num_loops = ZoneVector::<SpecialRPONumberer_LoopInfo>::size(&raw const (*this).loops_) as i32;
        while stack_depth > 0 {
            let current = stack_depth.wrapping_sub(1);
            let frame = ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(
                &raw mut (*this).stack_,
                current as usize,
            );
            if (*frame).block != end && (*frame).index < BasicBlock::SuccessorCount((*frame).block) {
                // Process the next successor.
                let mut succ = BasicBlock::SuccessorAt((*frame).block, {
                    let v_1 = (*frame).index;
                    (*frame).index = v_1.wrapping_add(1);
                    v_1
                });
                if BasicBlock::rpo_number(succ) == Self::kBlockVisited1 {
                    continue;
                }
                if BasicBlock::rpo_number(succ) == Self::kBlockOnStack {
                    // The successor is on the stack, so this is a backedge (cycle).
                    ZoneVector_pair_BasicBlock_ptr_usize::internal_push_back_T_687cb(
                        &raw mut (*this).backedges_,
                        &mut pair::<*mut BasicBlock, usize>::__Cr_new_T_T_155_a811d(
                            (*frame).block,
                            (*frame).index.wrapping_sub(1),
                        ),
                    );
                    if !Self::HasLoopNumber(succ) {
                        // Assign a new loop number to the header if it doesn't have one.
                        Self::SetLoopNumber(succ, num_loops);
                        num_loops = num_loops.wrapping_add(1);
                    }
                } else {
                    // Push the successor onto the stack.
                    stack_depth = Self::Push(this, stack_depth, succ, Self::kBlockUnvisited1);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = Self::PushFront(this, order, (*frame).block);
                BasicBlock::set_rpo_number((*frame).block, Self::kBlockVisited1);
                stack_depth = stack_depth.wrapping_sub(1);
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops > ZoneVector::<SpecialRPONumberer_LoopInfo>::size(&raw const (*this).loops_) as i32 {
            // Otherwise, compute the loop information from the backedges in order
            // to perform a traversal that groups loop bodies together.
            Self::ComputeLoopInfo(this, &raw mut (*this).stack_, num_loops as usize, &raw mut (*this).backedges_);
            // Initialize the "loop stack". Note the entry could be a loop header.
            let mut loop_: *mut SpecialRPONumberer_LoopInfo = if Self::HasLoopNumber(entry) {
                ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                    &raw mut (*this).loops_,
                    Self::GetLoopNumber(entry) as usize,
                )
            } else {
                std::ptr::null_mut::<SpecialRPONumberer_LoopInfo>()
            };
            order = insertion_point;
            // Perform an iterative post-order traversal, visiting loop bodies before
            // edges that lead out of loops. Visits each block once, but linking loop
            // sections together is linear in the loop size, so overall is
            // O(|B| + max(loop_depth) * max(|loop|))
            stack_depth = Self::Push(this, 0, entry, Self::kBlockUnvisited2);
            while stack_depth > 0 {
                let frame = ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(
                    &raw mut (*this).stack_,
                    stack_depth.wrapping_sub(1) as usize,
                );
                let block = (*frame).block;
                let mut succ: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
                if block != end && (*frame).index < BasicBlock::SuccessorCount(block) {
                    // Process the next normal successor.
                    let v_2 = (*frame).index;
                    (*frame).index = v_2.wrapping_add(1);
                    succ = BasicBlock::SuccessorAt(block, v_2);
                } else if Self::HasLoopNumber(block) {
                    // Process additional outgoing edges from the loop header.
                    if BasicBlock::rpo_number(block) == Self::kBlockOnStack {
                        // Finish the loop body the first time the header is left on the
                        // stack.
                        (*loop_).start = Self::PushFront(this, order, block);
                        order = (*loop_).end;
                        BasicBlock::set_rpo_number(block, Self::kBlockVisited2);
                        // Pop the loop stack and continue visiting outgoing edges within
                        // the context of the outer loop, if any.
                        loop_ = (*loop_).prev;
                        // We leave the loop header on the stack; the rest of this iteration
                        // and later iterations will go through its outgoing edges list.
                    }
                    // Use the next outgoing edge if there are any.
                    let outgoing_index = (*frame).index.wrapping_sub(BasicBlock::SuccessorCount(block));
                    let info = ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                        &raw mut (*this).loops_,
                        Self::GetLoopNumber(block) as usize,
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
                    if BasicBlock::rpo_number(succ) == Self::kBlockOnStack {
                        continue;
                    }
                    if BasicBlock::rpo_number(succ) == Self::kBlockVisited2 {
                        continue;
                    }
                    if !loop_.is_null() && !BitVector::Contains((*loop_).members, BasicBlock::id(succ).ToInt()) {
                        // The successor is not in the current loop or any nested loop.
                        // Add it to the outgoing edges of this loop and visit it later.
                        SpecialRPONumberer_LoopInfo::AddOutgoing(loop_, (*this).zone_, succ);
                    } else {
                        // Push the successor onto the stack.
                        stack_depth = Self::Push(this, stack_depth, succ, Self::kBlockUnvisited2);
                        if Self::HasLoopNumber(succ) {
                            // Push the inner loop onto the loop stack.
                            let next = ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                                &raw mut (*this).loops_,
                                Self::GetLoopNumber(succ) as usize,
                            );
                            (*next).end = order;
                            (*next).prev = loop_;
                            loop_ = next;
                        }
                    }
                } else {
                    // Finished with all successors of the current block.
                    if Self::HasLoopNumber(block) {
                        // If we are going to pop a loop header, then add its entire body.
                        let info = ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                            &raw mut (*this).loops_,
                            Self::GetLoopNumber(block) as usize,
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
                        order = Self::PushFront(this, order, block);
                        BasicBlock::set_rpo_number(block, Self::kBlockVisited2);
                    }
                    stack_depth = stack_depth.wrapping_sub(1);
                }
            }
        }
        // Publish new order the first time.
        if (*this).order_.is_null() {
            (*this).order_ = order;
        }
        // Compute the correct loop headers and set the correct loop ends.
        let mut current_loop: *mut SpecialRPONumberer_LoopInfo = std::ptr::null_mut::<SpecialRPONumberer_LoopInfo>();
        let mut current_header = BasicBlock::loop_header(entry);
        let mut loop_depth = BasicBlock::loop_depth(entry);
        if BasicBlock::IsLoopHeader(entry) {
            loop_depth = loop_depth.wrapping_sub(1); // Entry might be a loop header.
        }
        let mut b = order;
        while b != insertion_point {
            let current = b;
            // Reset BasicBlock::rpo_number again.
            BasicBlock::set_rpo_number(current, Self::kBlockUnvisited1);
            // Finish the previous loop(s) if we just exited them.
            while !current_header.is_null() && current == BasicBlock::loop_end(current_header) {
                current_loop = (*current_loop).prev;
                current_header =
                    if current_loop.is_null() { std::ptr::null_mut::<BasicBlock>() } else { (*current_loop).header };
                loop_depth = loop_depth.wrapping_sub(1);
            }
            BasicBlock::set_loop_header(current, current_header);
            // Push a new loop onto the stack if this loop is a loop header.
            if Self::HasLoopNumber(current) {
                loop_depth = loop_depth.wrapping_add(1);
                current_loop = ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                    &raw mut (*this).loops_,
                    Self::GetLoopNumber(current) as usize,
                );
                let loop_end = (*current_loop).end;
                BasicBlock::set_loop_end(
                    current,
                    if loop_end.is_null() { Self::BeyondEndSentinel(this) } else { loop_end },
                );
                current_header = (*current_loop).header;
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"id:%d is a loop header, increment loop depth to %d\n".as_ptr(),
                        rt::va!(BasicBlock::id(current).ToInt(), loop_depth),
                    );
                }
            }
            BasicBlock::set_loop_depth(current, loop_depth);
            if BasicBlock::loop_header(current).is_null() {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"id:%d is not in a loop (depth == %d)\n".as_ptr(),
                        rt::va!(BasicBlock::id(current).ToInt(), BasicBlock::loop_depth(current)),
                    );
                }
            } else if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"id:%d has loop header id:%d, (depth == %d)\n".as_ptr(),
                    rt::va!(
                        BasicBlock::id(current).ToInt(),
                        BasicBlock::id(BasicBlock::loop_header(current)).ToInt(),
                        BasicBlock::loop_depth(current)
                    ),
                );
            }
            b = BasicBlock::rpo_next(b);
        }
    }

    /// Computes loop membership from the backedges of the control flow graph.
    #[inline]
    pub unsafe fn ComputeLoopInfo(
        this: *mut Self,
        queue: *mut ZoneVector<SpecialRPONumberer_SpecialRPOStackFrame>,
        num_loops: usize,
        backedges: *mut ZoneVector_pair_BasicBlock_ptr_usize,
    ) {
        // Extend existing loop membership vectors.
        for loop_ in rt::each(
            ZoneVector::<SpecialRPONumberer_LoopInfo>::begin(&raw mut (*this).loops_),
            ZoneVector::<SpecialRPONumberer_LoopInfo>::end(&raw mut (*this).loops_),
        ) {
            BitVector::Resize((*loop_).members, Schedule::BasicBlockCount((*this).schedule_) as i32, (*this).zone_);
        }
        // Extend loop information vector.
        ZoneVector::<SpecialRPONumberer_LoopInfo>::resize_T(
            &raw mut (*this).loops_,
            num_loops,
            &rt::zeroed!(SpecialRPONumberer_LoopInfo),
        );
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * max(|loop|)
        let mut i: usize = 0;
        while i < ZoneVector_pair_BasicBlock_ptr_usize::size(backedges) {
            let member = (*ZoneVector_pair_BasicBlock_ptr_usize::at(backedges, i)).first;
            let header =
                BasicBlock::SuccessorAt(member, (*ZoneVector_pair_BasicBlock_ptr_usize::at(backedges, i)).second);
            let loop_num = Self::GetLoopNumber(header) as usize;
            if (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                .header
                .is_null()
            {
                (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num)).header =
                    header;
                (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num)).members =
                    Zone::New_BitVector(
                        (*this).zone_,
                        Schedule::BasicBlockCount((*this).schedule_) as i32,
                        (*this).zone_,
                    );
            }
            let mut queue_length: i32 = 0;
            if member != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                if !BitVector::Contains(
                    (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num)).members,
                    BasicBlock::id(member).ToInt(),
                ) {
                    BitVector::Add(
                        (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                            .members,
                        BasicBlock::id(member).ToInt(),
                    );
                }
                let v_1 = queue_length;
                queue_length = v_1.wrapping_add(1);
                (*ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(queue, v_1 as usize)).block = member;
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while queue_length > 0 {
                queue_length = queue_length.wrapping_sub(1);
                let block =
                    (*ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(queue, queue_length as usize))
                        .block;
                let mut j: usize = 0;
                while j < BasicBlock::PredecessorCount(block) {
                    let pred = BasicBlock::PredecessorAt(block, j);
                    if pred != header {
                        if !BitVector::Contains(
                            (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                                .members,
                            BasicBlock::id(pred).ToInt(),
                        ) {
                            BitVector::Add(
                                (*ZoneVector::<SpecialRPONumberer_LoopInfo>::op_index(
                                    &raw mut (*this).loops_,
                                    loop_num,
                                ))
                                .members,
                                BasicBlock::id(pred).ToInt(),
                            );
                            let v_2 = queue_length;
                            queue_length = v_2.wrapping_add(1);
                            (*ZoneVector::<SpecialRPONumberer_SpecialRPOStackFrame>::op_index(queue, v_2 as usize))
                                .block = pred;
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

impl Scheduler {
    /// Compute the RPO of blocks in an existing schedule.
    pub unsafe fn ComputeSpecialRPO(zone: *mut Zone, schedule: *mut Schedule) -> *mut ZoneVector<*mut BasicBlock> {
        rt::local!(numberer, SpecialRPONumberer);
        SpecialRPONumberer::ctor(numberer, zone, schedule);
        SpecialRPONumberer::ComputeSpecialRPO(numberer);
        SpecialRPONumberer::SerializeRPOIntoSchedule(numberer);
        Schedule::rpo_order(schedule)
    }

    pub unsafe fn ComputeSpecialRPONumbering(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- COMPUTING SPECIAL RPO ----------------------------------\n".as_ptr(), rt::va!());
        }
        // Compute the special reverse-post-order for basic blocks.
        (*this).special_rpo_ = Zone::New_SpecialRPONumberer((*this).zone_, (*this).zone_, (*this).schedule_);
        SpecialRPONumberer::ComputeSpecialRPO((*this).special_rpo_);
    }

    /// Returns the common dominator of {b1} and {b2} if it can be found in
    /// {common_dominator_cache_}, or nullptr otherwise.
    /// Not meant to be called directly, only from {GetCommonDominator}.
    pub unsafe fn GetCommonDominatorIfCached(
        this: *mut Self,
        b1: *mut BasicBlock,
        b2: *mut BasicBlock,
    ) -> *mut BasicBlock {
        let entry1 = map_i32_324c::__Cr_find_i32_ref_c8631(
            &raw mut (*this).common_dominator_cache_.base,
            &BasicBlock::id(b1).ToInt(),
        );
        if __Cr_op_eq_T_T_414b9::<
            i32,
            *mut internal_ZoneMap_b5bd3<i32, *mut BasicBlock>,
            __Cr___tree_node_c55ed<__value_type_i32_47e8, pair_const_i32_5ad5>,
        >(entry1, map_i32_324c::end(&raw mut (*this).common_dominator_cache_.base))
        {
            return std::ptr::null_mut::<BasicBlock>();
        }
        let entry2 = map_i32_7ec7::__Cr_find_i32_ref_c8631(
            (*__map_iterator::<__tree_iterator_8018>::__Cr_op_arrow_const_f7497(&raw const entry1)).second
                as *mut map_i32_7ec7,
            &BasicBlock::id(b2).ToInt(),
        );
        if __Cr_op_eq_T_T_414b9::<i32, *mut BasicBlock, __tree_node_ebeb>(
            entry2,
            map_i32_7ec7::end(
                (*__map_iterator::<__tree_iterator_8018>::__Cr_op_arrow_const_f7497(&raw const entry1)).second
                    as *mut map_i32_7ec7,
            ),
        ) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        (*__map_iterator::<__tree_iterator_423b>::__Cr_op_arrow_const_f7497(&raw const entry2)).second
    }

    /// Uses {common_dominator_cache_} to speed up repeated calls.
    pub unsafe fn GetCommonDominator(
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
        let kCacheGranularity: i32 = 63;
        let depth_difference = BasicBlock::dominator_depth(b1).wrapping_sub(BasicBlock::dominator_depth(b2));
        if depth_difference > kCacheGranularity.wrapping_neg() && depth_difference < kCacheGranularity {
            for _ in 0..kCacheGranularity {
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
            __Cr_swap_T_T_41_4e003::<*mut BasicBlock>(&raw mut b1, &raw mut b2);
        }
        while (BasicBlock::dominator_depth(b1) & kCacheGranularity) != 0 {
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
        let kMaxNewCacheEntries: i32 = 2 * 50; // Must be even.
        // This array stores a flattened list of pairs, e.g. if after finding the
        // {result}, we want to cache [(B11, B12) -> result, (B21, B22) -> result],
        // then we store [11, 12, 21, 22] here.
        rt::local!(new_cache_entries, [i32; 100]);
        // Next free slot in {new_cache_entries}.
        let mut new_cache_entries_cursor: i32 = 0;
        while b1 != b2 {
            if (BasicBlock::dominator_depth(b1) & kCacheGranularity) == 0 {
                let maybe_cache_hit = Self::GetCommonDominatorIfCached(this, b1, b2);
                if !maybe_cache_hit.is_null() {
                    b2 = maybe_cache_hit;
                    b1 = b2;
                    break;
                } else if new_cache_entries_cursor < kMaxNewCacheEntries {
                    let v_1 = new_cache_entries_cursor;
                    new_cache_entries_cursor = v_1.wrapping_add(1);
                    *(new_cache_entries as *mut i32).offset(v_1 as isize) = BasicBlock::id(b1).ToInt();
                    let v_2 = new_cache_entries_cursor;
                    new_cache_entries_cursor = v_2.wrapping_add(1);
                    *(new_cache_entries as *mut i32).offset(v_2 as isize) = BasicBlock::id(b2).ToInt();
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
            i = i.wrapping_add(1);
            let id2 = *(new_cache_entries as *mut i32).offset(i as isize);
            i = i.wrapping_add(1);
            let entry =
                map_i32_324c::__Cr_find_i32_ref_c8631(&raw mut (*this).common_dominator_cache_.base, &raw const id1);
            let mapping: *mut internal_ZoneMap_b5bd3<i32, *mut BasicBlock>;
            if __Cr_op_eq_T_T_414b9::<
                i32,
                *mut internal_ZoneMap_b5bd3<i32, *mut BasicBlock>,
                __Cr___tree_node_c55ed<__value_type_i32_47e8, pair_const_i32_5ad5>,
            >(entry, map_i32_324c::end(&raw mut (*this).common_dominator_cache_.base))
            {
                mapping = Zone::internal_New_Zone_ptr_102_01757::<i32, *mut BasicBlock, __Cr_less_755af<i32>>(
                    (*this).zone_,
                    (*this).zone_,
                );
                *map_i32_324c::__Cr_op_index_i32_ref_25859(
                    &raw mut (*this).common_dominator_cache_.base,
                    &raw const id1,
                ) = mapping;
            } else {
                mapping = (*__map_iterator::<__tree_iterator_8018>::__Cr_op_arrow_const_f7497(&raw const entry)).second;
            }
            // If there was an existing entry, we would have found it earlier.
            map_i32_7ec7::insert_pair_const_i32_BasicBlock_ptr_ref(
                mapping as *mut map_i32_7ec7,
                &mut pair::<i32, *mut BasicBlock>::__Cr_new_T_T_155_a811d(id2, result),
            );
        }
        result
    }

    pub unsafe fn PropagateImmediateDominators(mut block: *mut BasicBlock) {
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
                        dominator = BasicBlock::GetCommonDominator(dominator, *pred);
                    }
                    cache = BasicBlock::dominator(*pred);
                    deferred = deferred & BasicBlock::deferred(*pred);
                }
                pred = pred.add(1);
            }
            BasicBlock::set_dominator(block, dominator);
            BasicBlock::set_dominator_depth(block, BasicBlock::dominator_depth(dominator).wrapping_add(1));
            BasicBlock::set_deferred(block, deferred | BasicBlock::deferred(block));
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"Block id:%d's idom is id:%d, depth = %d\n".as_ptr(),
                    rt::va!(
                        BasicBlock::id(block).ToInt(),
                        BasicBlock::id(dominator).ToInt(),
                        BasicBlock::dominator_depth(block)
                    ),
                );
            }
            block = BasicBlock::rpo_next(block);
        }
    }

    /// Computes the dominator tree on an existing schedule that has RPO computed.
    pub unsafe fn GenerateDominatorTree_Schedule_ptr(schedule: *mut Schedule) {
        // Seed start block to be the first dominator.
        BasicBlock::set_dominator_depth(Schedule::start(schedule), 0);
        // Build the block dominator tree resulting from the above seed.
        Self::PropagateImmediateDominators(BasicBlock::rpo_next(Schedule::start(schedule)));
    }

    pub unsafe fn GenerateDominatorTree(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- IMMEDIATE BLOCK DOMINATORS -----------------------------\n".as_ptr(), rt::va!());
        }
        Self::GenerateDominatorTree_Schedule_ptr((*this).schedule_);
    }
}

// -----------------------------------------------------------------------------
// Phase 3: Prepare use counts for nodes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareUsesVisitor {
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub graph_: *mut TFGraph,
    pub visited_: BitVector,
    pub stack_: ZoneStack<*mut Node>,
}

impl rt::Destroy for PrepareUsesVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareUsesVisitor) { PrepareUsesVisitor::dtor(this) }
}

impl PrepareUsesVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStack::<*mut Node>::dtor::<64, 64>(&raw mut (*this).stack_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, scheduler: *mut Scheduler, graph: *mut TFGraph, zone: *mut Zone) {
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*scheduler).schedule_;
        (*this).graph_ = graph;
        BitVector::ctor_i32(&raw mut (*this).visited_, TFGraph::NodeCount((*this).graph_) as i32, zone);
        (*this).stack_ = ZoneStack::<*mut Node>::new(zone);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Self::InitializePlacement(this, TFGraph::end((*this).graph_));
        while !stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_c3bf3(&raw const (*this).stack_.base) {
            let node = *stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_top_ce181::<64>(&raw mut (*this).stack_.base);
            stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_ab3a7::<64>(&raw mut (*this).stack_.base);
            Self::VisitInputs(this, node);
        }
    }

    #[inline]
    pub unsafe fn InitializePlacement(this: *mut Self, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"Pre #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        if Scheduler::InitializePlacement((*this).scheduler_, node) == Scheduler::kFixed {
            // Fixed nodes are always roots for schedule late.
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                &raw mut (*(*this).scheduler_).schedule_root_nodes_,
                &raw const node,
            );
            if !Schedule::IsScheduled((*this).schedule_, node) {
                // Make sure root nodes are scheduled in their respective blocks.
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"Scheduling fixed position node #%d:%s\n".as_ptr(),
                        rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                    );
                }
                let opcode = Node::opcode(node);
                let block: *mut BasicBlock = if opcode == IrOpcode::kParameter {
                    Schedule::start((*this).schedule_)
                } else {
                    Schedule::block((*this).schedule_, NodeProperties::GetControlInput(node, 0))
                };
                Schedule::AddNode((*this).schedule_, block, node);
            }
        }
        stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_a5aa7::<64>(&raw mut (*this).stack_.base, &raw const node);
        BitVector::Add(&raw mut (*this).visited_, Node::id(node) as i32);
    }

    #[inline]
    pub unsafe fn VisitInputs(this: *mut Self, node: *mut Node) {
        let is_scheduled = Schedule::IsScheduled((*this).schedule_, node);
        let coupled_control_edge = Scheduler::GetCoupledControlEdge((*this).scheduler_, node);
        let range_1 = Node::input_edges(node);
        let mut begin_1 = Node_InputEdges::begin(&raw const range_1);
        let end_1 = Node_InputEdges::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let edge = begin_1.op_deref();
            let to = edge.to();
            if !Self::Visited(this, to) {
                Self::InitializePlacement(this, to);
            }
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"PostEdge #%d:%s->#%d:%s\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        Node::id(to),
                        Operator::mnemonic(Node::op(to))
                    ),
                );
            }
            if !is_scheduled && op_ne_i32_i32_0(&edge.index(), &raw const coupled_control_edge) {
                Scheduler::IncrementUnscheduledUseCount((*this).scheduler_, to, node);
            }
            Node_InputEdges_iterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Visited(this: *mut Self, node: *mut Node) -> bool {
        BitVector::Contains(&raw const (*this).visited_, Node::id(node) as i32)
    }
}

impl Scheduler {
    pub unsafe fn PrepareUses(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- PREPARE USES -------------------------------------------\n".as_ptr(), rt::va!());
        }
        // Count the uses of every node, which is used to ensure that all of a
        // node's uses are scheduled before the node itself.
        rt::local!(prepare_uses, PrepareUsesVisitor);
        PrepareUsesVisitor::ctor(prepare_uses, this, (*this).graph_, (*this).zone_);
        let _prepare_uses = rt::guard(prepare_uses);
        PrepareUsesVisitor::Run(prepare_uses);
    }
}

// -----------------------------------------------------------------------------
// Phase 4: Schedule nodes early.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleEarlyNodeVisitor {
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub queue_: ZoneQueue<*mut Node>,
}

impl rt::Destroy for ScheduleEarlyNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleEarlyNodeVisitor) { ScheduleEarlyNodeVisitor::dtor(this) }
}

impl ScheduleEarlyNodeVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneQueue::<*mut Node>::dtor::<64, 64>(&raw mut (*this).queue_); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, scheduler: *mut Scheduler) -> Self {
        Self { scheduler_: scheduler, schedule_: (*scheduler).schedule_, queue_: ZoneQueue::<*mut Node>::new(zone) }
    }

    /// Run the schedule early algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self, roots: *mut ZoneVector<*mut Node>) {
        for root in rt::values(ZoneVector::<*mut Node>::begin(roots), ZoneVector::<*mut Node>::end(roots)) {
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut (*this).queue_.base, &raw const root);
        }
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            Self::VisitNode(
                this,
                *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut (*this).queue_.base),
            );
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).queue_.base);
        }
    }

    /// Visits one node from the queue and propagates its current schedule early
    /// position to all uses. This in turn might push more nodes onto the queue.
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        let data = Scheduler::GetData((*this).scheduler_, node);
        // Fixed nodes already know their schedule early position.
        if Scheduler::GetPlacement((*this).scheduler_, node) == Scheduler::kFixed {
            (*data).minimum_block_ = Schedule::block((*this).schedule_, node);
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"Fixing #%d:%s minimum_block = id:%d, dominator_depth = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        BasicBlock::id((*data).minimum_block_).ToInt(),
                        BasicBlock::dominator_depth((*data).minimum_block_)
                    ),
                );
            }
        }
        // No need to propagate unconstrained schedule early positions.
        if (*data).minimum_block_ == Schedule::start((*this).schedule_) {
            return;
        }
        // Propagate schedule early position.
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Scheduler::IsLive((*this).scheduler_, use_) {
                Self::PropagateMinimumPositionToNode(this, (*data).minimum_block_, use_);
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Propagates {block} as another minimum position into the given {node}. This
    /// has the net effect of computing the minimum dominator block of {node} that
    /// still post-dominates all inputs to {node} when the queue is processed.
    #[inline]
    pub unsafe fn PropagateMinimumPositionToNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        let data = Scheduler::GetData((*this).scheduler_, node);
        // No need to propagate to fixed node, it's guaranteed to be a root.
        if Scheduler::GetPlacement((*this).scheduler_, node) == Scheduler::kFixed {
            return;
        }
        // Coupled nodes influence schedule early position of their control.
        if Scheduler::GetPlacement((*this).scheduler_, node) == Scheduler::kCoupled {
            let control = NodeProperties::GetControlInput(node, 0);
            Self::PropagateMinimumPositionToNode(this, block, control);
        }
        // Propagate new position if it is deeper down the dominator tree than the
        // current. Note that all inputs need to have minimum block position inside
        // the dominator chain of {node}'s minimum block position.
        if BasicBlock::dominator_depth(block) > BasicBlock::dominator_depth((*data).minimum_block_) {
            (*data).minimum_block_ = block;
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut (*this).queue_.base, &raw const node);
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"Propagating #%d:%s minimum_block = id:%d, dominator_depth = %d\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        BasicBlock::id((*data).minimum_block_).ToInt(),
                        BasicBlock::dominator_depth((*data).minimum_block_)
                    ),
                );
            }
        }
    }
}

impl Scheduler {
    pub unsafe fn ScheduleEarly(this: *mut Self) {
        if !SpecialRPONumberer::HasLoopBlocks((*this).special_rpo_) {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"--- NO LOOPS SO SKIPPING SCHEDULE EARLY --------------------\n".as_ptr(), rt::va!());
            }
            return;
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- SCHEDULE EARLY -----------------------------------------\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"roots: ".as_ptr(), rt::va!());
            }
            for node in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*this).schedule_root_nodes_),
                ZoneVector::<*mut Node>::end(&raw mut (*this).schedule_root_nodes_),
            ) {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(c"#%d:%s ".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
                }
            }
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"\n".as_ptr(), rt::va!());
            }
        }
        // Compute the minimum block for each node thereby determining the earliest
        // position each node could be placed within a valid schedule.
        let mut schedule_early_visitor = ScheduleEarlyNodeVisitor::new((*this).zone_, this);
        let _schedule_early_visitor = rt::guard(&raw mut schedule_early_visitor);
        ScheduleEarlyNodeVisitor::Run(&raw mut schedule_early_visitor, &raw mut (*this).schedule_root_nodes_);
    }
}

// -----------------------------------------------------------------------------
// Phase 5: Schedule nodes late.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleLateNodeVisitor {
    pub zone_: *mut Zone,
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub marked_: BitVector,
    pub marking_queue_: ZoneDeque<*mut BasicBlock>,
}

impl rt::Destroy for ScheduleLateNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleLateNodeVisitor) { ScheduleLateNodeVisitor::dtor(this) }
}

impl ScheduleLateNodeVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneDeque::<*mut BasicBlock>::dtor::<64, 64>(&raw mut (*this).marking_queue_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone_ = zone;
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*(*this).scheduler_).schedule_;
        BitVector::ctor(&raw mut (*this).marked_);
        (*this).marking_queue_ = ZoneDeque::<*mut BasicBlock>::new_Zone_ptr((*scheduler).zone_);
    }

    /// Run the schedule late algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self, roots: *mut ZoneVector<*mut Node>) {
        for root in rt::values(ZoneVector::<*mut Node>::begin(roots), ZoneVector::<*mut Node>::end(roots)) {
            Self::ProcessQueue(this, root);
        }
    }

    #[inline]
    pub unsafe fn ProcessQueue(this: *mut Self, root: *mut Node) {
        let queue = &raw mut (*(*this).scheduler_).schedule_queue_;
        let range_1 = Node::inputs(root);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut node = begin_1.op_deref();
                // Don't schedule coupled nodes on their own.
                if Scheduler::GetPlacement((*this).scheduler_, node) == Scheduler::kCoupled {
                    node = NodeProperties::GetControlInput(node, 0);
                }
                // Test schedulability condition by looking at unscheduled use count.
                if (*Scheduler::GetData((*this).scheduler_, node)).unscheduled_count_ != 0 {
                    break 'next;
                }
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(
                    queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr,
                    &raw const node,
                );
                loop {
                    TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
                    let n = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(
                        queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr,
                    );
                    queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(
                        queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr,
                    );
                    Self::VisitNode(this, n);
                    if queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(
                        queue as *const queue_Node_ptr_ZoneDeque_Node_ptr,
                    ) {
                        break;
                    }
                }
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Visits one node from the queue of schedulable nodes and determines its
    /// schedule late position. Also hoists nodes out of loops to find a more
    /// optimal scheduling position.
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        // Don't schedule nodes that are already scheduled.
        if Schedule::IsScheduled((*this).schedule_, node) {
            return;
        }
        // Determine the dominating block for all of the uses of this node. It is
        // the latest block that this node can be scheduled in.
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"Scheduling #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        let mut block = Self::GetCommonDominatorOfUses(this, node);
        // The schedule early block dominates the schedule late block.
        let min_block = (*Scheduler::GetData((*this).scheduler_, node)).minimum_block_;
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"Schedule late of #%d:%s is id:%d at loop depth %d, minimum = id:%d\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    BasicBlock::id(block).ToInt(),
                    BasicBlock::loop_depth(block),
                    BasicBlock::id(min_block).ToInt()
                ),
            );
        }
        // Hoist nodes out of loops if possible. Nodes can be hoisted iteratively
        // into enclosing loop pre-headers until they would precede their schedule
        // early position.
        let mut hoist_block = Self::GetHoistBlock(this, block);
        if !hoist_block.is_null() && BasicBlock::dominator_depth(hoist_block) >= BasicBlock::dominator_depth(min_block)
        {
            loop {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"  hoisting #%d:%s to block id:%d\n".as_ptr(),
                        rt::va!(
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            BasicBlock::id(hoist_block).ToInt()
                        ),
                    );
                }
                block = hoist_block;
                hoist_block = Self::GetHoistBlock(this, hoist_block);
                if !(!hoist_block.is_null()
                    && BasicBlock::dominator_depth(hoist_block) >= BasicBlock::dominator_depth(min_block))
                {
                    break;
                }
            }
        } else if base_op_and_T_T_26ac5((*(*this).scheduler_).flags_, Scheduler::kSplitNodes).to_u32() != 0 {
            // Split the {node} if beneficial and return the new {block} for it.
            block = Self::SplitNode(this, block, node);
        }
        // Schedule the node or a floating control structure.
        if IrOpcode::IsMergeOpcode(Node::opcode(node)) {
            Self::ScheduleFloatingControl(this, block, node);
        } else if Node::opcode(node) == IrOpcode::kFinishRegion {
            Self::ScheduleRegion(this, block, node);
        } else {
            Self::ScheduleNode(this, block, node);
        }
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self, block: *mut BasicBlock) -> bool {
        BitVector::Contains(&raw const (*this).marked_, BasicBlock::id(block).ToInt())
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self, block: *mut BasicBlock) {
        BitVector::Add(&raw mut (*this).marked_, BasicBlock::id(block).ToInt());
    }

    /// Mark {block} and push its non-marked predecessor on the marking queue.
    #[inline]
    pub unsafe fn MarkBlock(this: *mut Self, block: *mut BasicBlock) {
        Self::Mark(this, block);
        let range_1 = BasicBlock::predecessors(block);
        for pred_block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            if Self::IsMarked(this, pred_block) {
                continue;
            }
            __Cr_deque_ed089::<*mut BasicBlock>::__Cr_push_back_T_5aedd::<64>(
                &raw mut (*this).marking_queue_.base,
                &raw const pred_block,
            );
        }
    }

    #[inline]
    pub unsafe fn SplitNode(this: *mut Self, mut block: *mut BasicBlock, node: *mut Node) -> *mut BasicBlock {
        // For now, we limit splitting to pure nodes.
        if !Operator::HasProperty(Node::op(node), Operator::kPure) {
            return block;
        }
        // TODO(titzer): fix the special case of splitting of projections.
        if Node::opcode(node) == IrOpcode::kProjection {
            return block;
        }
        // The {block} is common dominator of all uses of {node}, so we cannot
        // split anything unless the {block} has at least two successors.
        if BasicBlock::SuccessorCount(block) < 2 {
            return block;
        }
        // Clear marking bits.
        BitVector::Clear(&raw mut (*this).marked_);
        let new_size = Schedule::BasicBlockCount((*this).schedule_).wrapping_add(1) as i32;
        if BitVector::length(&raw const (*this).marked_) < new_size {
            BitVector::Resize(&raw mut (*this).marked_, new_size, (*(*this).scheduler_).zone_);
        }
        // Check if the {node} has uses in {block}.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut edge = begin_1.op_deref();
                if !Scheduler::IsLive((*this).scheduler_, edge.from()) {
                    break 'next;
                }
                let mut use_block = Self::GetBlockForUse(this, edge);
                if use_block.is_null() || Self::IsMarked(this, use_block) {
                    break 'next;
                }
                if use_block == block {
                    if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                        PrintF(
                            c"  not splitting #%d:%s, it is used in id:%d\n".as_ptr(),
                            rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), BasicBlock::id(block).ToInt()),
                        );
                    }
                    __Cr_deque_ed089::<*mut BasicBlock>::clear::<64, 64>(&raw mut (*this).marking_queue_.base);
                    return block;
                }
                Self::MarkBlock(this, use_block);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        // Compute transitive marking closure; a block is marked if all its
        // successors are marked.
        loop {
            'next: {
                let top_block = *__Cr_deque_ed089::<*mut BasicBlock>::front::<64>(&raw mut (*this).marking_queue_.base);
                __Cr_deque_ed089::<*mut BasicBlock>::pop_front::<64>(&raw mut (*this).marking_queue_.base);
                if Self::IsMarked(this, top_block) {
                    break 'next;
                }
                let mut marked = true;
                if BasicBlock::loop_depth(top_block) == BasicBlock::loop_depth(block) {
                    let range_2 = BasicBlock::successors(top_block);
                    for successor in rt::values(
                        ZoneVector::<*mut BasicBlock>::begin(range_2),
                        ZoneVector::<*mut BasicBlock>::end(range_2),
                    ) {
                        if !Self::IsMarked(this, successor) {
                            marked = false;
                            break;
                        }
                    }
                }
                if marked {
                    Self::MarkBlock(this, top_block);
                }
            }
            if __Cr_deque_ed089::<*mut BasicBlock>::empty(&raw const (*this).marking_queue_.base) {
                break;
            }
        }
        // If the (common dominator) {block} is marked, we know that all paths from
        // {block} to the end contain at least one use of {node}, and hence there's
        // no point in splitting the {node} in this case.
        if Self::IsMarked(this, block) {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(
                    c"  not splitting #%d:%s, its common dominator id:%d is perfect\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), BasicBlock::id(block).ToInt()),
                );
            }
            return block;
        }
        // Split {node} for uses according to the previously computed marking
        // closure. Every marking partition has a unique dominator, which get's a
        // copy of the {node} with the exception of the first partition, which get's
        // the {node} itself.
        rt::local!(dominators, ZoneMap_BasicBlock_ptr_Node_ptr);
        ZoneMap_BasicBlock_ptr_Node_ptr::ctor(dominators, (*(*this).scheduler_).zone_);
        let _dominators = rt::guard(dominators);
        let range_3 = Node::use_edges(node);
        let mut begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.op_ne(end_3) {
            'next: {
                let mut edge = begin_3.op_deref();
                if !Scheduler::IsLive((*this).scheduler_, edge.from()) {
                    break 'next;
                }
                let mut use_block = Self::GetBlockForUse(this, edge);
                if use_block.is_null() {
                    break 'next;
                }
                while Self::IsMarked(this, BasicBlock::dominator(use_block)) {
                    use_block = BasicBlock::dominator(use_block);
                }
                let use_node = map_BasicBlock_ptr_1fcb::op_index_BasicBlock_ptr_ref(
                    dominators as *mut map_BasicBlock_ptr_1fcb,
                    &raw const use_block,
                );
                if (*use_node).is_null() {
                    if map_BasicBlock_ptr_1fcb::size(dominators as *const map_BasicBlock_ptr_1fcb) == 1 {
                        // Place the {node} at {use_block}.
                        block = use_block;
                        *use_node = node;
                        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                            PrintF(
                                c"  pushing #%d:%s down to id:%d\n".as_ptr(),
                                rt::va!(
                                    Node::id(node),
                                    Operator::mnemonic(Node::op(node)),
                                    BasicBlock::id(block).ToInt()
                                ),
                            );
                        }
                    } else {
                        // Place a copy of {node} at {use_block}.
                        *use_node = Self::CloneNode(this, node);
                        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                            PrintF(
                                c"  cloning #%d:%s for id:%d\n".as_ptr(),
                                rt::va!(
                                    Node::id(*use_node),
                                    Operator::mnemonic(Node::op(*use_node)),
                                    BasicBlock::id(use_block).ToInt()
                                ),
                            );
                        }
                        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(
                            &raw mut (*(*this).scheduler_).schedule_queue_.base,
                            use_node,
                        );
                    }
                }
                Edge::UpdateTo(&raw mut edge, *use_node);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_3);
        }
        block
    }

    #[inline]
    pub unsafe fn GetHoistBlock(this: *mut Self, block: *mut BasicBlock) -> *mut BasicBlock {
        if !SpecialRPONumberer::HasLoopBlocks((*(*this).scheduler_).special_rpo_) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        if BasicBlock::IsLoopHeader(block) {
            return BasicBlock::dominator(block);
        }
        // We have to check to make sure that the {block} dominates all
        // of the outgoing blocks.  If it doesn't, then there is a path
        // out of the loop which does not execute this {block}, so we
        // can't hoist operations from this {block} out of the loop, as
        // that would introduce additional computations.
        let header_block = BasicBlock::loop_header(block);
        if !header_block.is_null() {
            let range_1 = SpecialRPONumberer::GetOutgoingBlocks((*(*this).scheduler_).special_rpo_, header_block);
            for outgoing_block in rt::values(
                ZoneVector::<*mut BasicBlock>::begin_const(range_1),
                ZoneVector::<*mut BasicBlock>::end_const(range_1),
            ) {
                if Scheduler::GetCommonDominator((*this).scheduler_, block, outgoing_block) != block {
                    return std::ptr::null_mut::<BasicBlock>();
                }
            }
            return BasicBlock::dominator(header_block);
        }
        std::ptr::null_mut::<BasicBlock>()
    }

    #[inline]
    pub unsafe fn GetCommonDominatorOfUses(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        let mut block: *mut BasicBlock = std::ptr::null_mut::<BasicBlock>();
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !Scheduler::IsLive((*this).scheduler_, edge.from()) {
                    break 'next;
                }
                let use_block = Self::GetBlockForUse(this, edge);
                block = if block.is_null() {
                    use_block
                } else if use_block.is_null() {
                    block
                } else {
                    Scheduler::GetCommonDominator((*this).scheduler_, block, use_block)
                };
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        block
    }

    #[inline]
    pub unsafe fn FindPredecessorBlock(this: *mut Self, node: *mut Node) -> *mut BasicBlock {
        CFGBuilder::FindPredecessorBlock((*(*this).scheduler_).control_flow_builder_, node)
    }

    #[inline]
    pub unsafe fn GetBlockForUse(this: *mut Self, edge: Edge) -> *mut BasicBlock {
        // TODO(titzer): ignore uses from dead nodes (not visited in PrepareUses()).
        // Dead uses only occur if the graph is not trimmed before scheduling.
        let use_ = edge.from();
        if IrOpcode::IsPhiOpcode(Node::opcode(use_)) {
            // If the use is from a coupled (i.e. floating) phi, compute the common
            // dominator of its uses. This will not recurse more than one level.
            if Scheduler::GetPlacement((*this).scheduler_, use_) == Scheduler::kCoupled {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"  inspecting uses of coupled #%d:%s\n".as_ptr(),
                        rt::va!(Node::id(use_), Operator::mnemonic(Node::op(use_))),
                    );
                }
                // TODO(titzer): reenable once above TODO is addressed.
                //        DCHECK_EQ(edge.to(), NodeProperties::GetControlInput(use));
                return Self::GetCommonDominatorOfUses(this, use_);
            }
            // If the use is from a fixed (i.e. non-floating) phi, we use the
            // predecessor block of the corresponding control input to the merge.
            if Scheduler::GetPlacement((*this).scheduler_, use_) == Scheduler::kFixed {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"  input@%d into a fixed phi #%d:%s\n".as_ptr(),
                        rt::va!(edge.index(), Node::id(use_), Operator::mnemonic(Node::op(use_))),
                    );
                }
                let merge = NodeProperties::GetControlInput(use_, 0);
                let input = NodeProperties::GetControlInput(merge, edge.index());
                return Self::FindPredecessorBlock(this, input);
            }
        } else if IrOpcode::IsMergeOpcode(Node::opcode(use_)) {
            // If the use is from a fixed (i.e. non-floating) merge, we use the
            // predecessor block of the current input to the merge.
            if Scheduler::GetPlacement((*this).scheduler_, use_) == Scheduler::kFixed {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"  input@%d into a fixed merge #%d:%s\n".as_ptr(),
                        rt::va!(edge.index(), Node::id(use_), Operator::mnemonic(Node::op(use_))),
                    );
                }
                return Self::FindPredecessorBlock(this, edge.to());
            }
        }
        let result = Schedule::block((*this).schedule_, use_);
        if result.is_null() {
            return std::ptr::null_mut::<BasicBlock>();
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"  must dominate use #%d:%s in id:%d\n".as_ptr(),
                rt::va!(Node::id(use_), Operator::mnemonic(Node::op(use_)), BasicBlock::id(result).ToInt()),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn ScheduleFloatingControl(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Scheduler::FuseFloatingControl((*this).scheduler_, block, node);
    }

    #[inline]
    pub unsafe fn ScheduleRegion(this: *mut Self, block: *mut BasicBlock, region_end: *mut Node) {
        // We only allow regions of instructions connected into a linear
        // effect chain. The only value allowed to be produced by a node
        // in the chain must be the value consumed by the FinishRegion node.

        // We schedule back to front; we first schedule FinishRegion.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kFinishRegion, Node::opcode(region_end));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kFinishRegion == region_end->opcode()");
        Self::ScheduleNode(this, block, region_end);
        // Schedule the chain.
        let mut node = NodeProperties::GetEffectInput(region_end, 0);
        while Node::opcode(node) != IrOpcode::kBeginRegion {
            // The value output (if there is any) must be consumed
            // by the EndRegion node.
            Self::ScheduleNode(this, block, node);
            node = NodeProperties::GetEffectInput(node, 0);
        }
        // Schedule the BeginRegion node.
        Self::ScheduleNode(this, block, node);
    }

    #[inline]
    pub unsafe fn ScheduleNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Schedule::PlanNode((*this).schedule_, block, node);
        let block_id = BasicBlock::id(block).ToSize();
        if (*ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
            &raw mut (*(*this).scheduler_).scheduled_nodes_,
            block_id,
        ))
        .is_null()
        {
            *ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
                &raw mut (*(*this).scheduler_).scheduled_nodes_,
                block_id,
            ) = Zone::internal_New_T_102_41a51::<ZoneVector<*mut Node>>(
                (*this).zone_,
                ZoneVector::<*mut Node>::new((*this).zone_),
            );
        }
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
            *ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
                &raw mut (*(*this).scheduler_).scheduled_nodes_,
                block_id,
            ),
            &raw const node,
        );
        Scheduler::UpdatePlacement((*this).scheduler_, node, Scheduler::kScheduled);
    }

    #[inline]
    pub unsafe fn CloneNode(this: *mut Self, node: *mut Node) -> *mut Node {
        let input_count = Node::InputCount(node);
        let coupled_control_edge = Scheduler::GetCoupledControlEdge((*this).scheduler_, node);
        let mut index: i32 = 0;
        while index < input_count {
            if op_ne_i32_i32_0(&raw const index, &raw const coupled_control_edge) {
                let input = Node::InputAt(node, index);
                Scheduler::IncrementUnscheduledUseCount((*this).scheduler_, input, node);
            }
            index = index.wrapping_add(1);
        }
        let copy = TFGraph::CloneNode((*(*this).scheduler_).graph_, node);
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"clone #%d:%s -> #%d\n".as_ptr(),
                rt::va!(Node::id(node), Operator::mnemonic(Node::op(node)), Node::id(copy)),
            );
        }
        ZoneVector::<Scheduler_SchedulerData>::resize_T(
            &raw mut (*(*this).scheduler_).node_data_,
            Node::id(copy).wrapping_add(1) as usize,
            &Scheduler::DefaultSchedulerData((*this).scheduler_),
        );
        *ZoneVector::<Scheduler_SchedulerData>::op_index(
            &raw mut (*(*this).scheduler_).node_data_,
            Node::id(copy) as usize,
        ) = *ZoneVector::<Scheduler_SchedulerData>::op_index(
            &raw mut (*(*this).scheduler_).node_data_,
            Node::id(node) as usize,
        );
        copy
    }
}

impl Scheduler {
    pub unsafe fn ScheduleLate(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- SCHEDULE LATE ------------------------------------------\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"roots: ".as_ptr(), rt::va!());
            }
            for node in rt::values(
                ZoneVector::<*mut Node>::begin(&raw mut (*this).schedule_root_nodes_),
                ZoneVector::<*mut Node>::end(&raw mut (*this).schedule_root_nodes_),
            ) {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(c"#%d:%s ".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
                }
            }
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"\n".as_ptr(), rt::va!());
            }
        }
        // Schedule: Places nodes in dominator block of all their uses.
        rt::local!(schedule_late_visitor, ScheduleLateNodeVisitor);
        ScheduleLateNodeVisitor::ctor(schedule_late_visitor, (*this).zone_, this);
        let _schedule_late_visitor = rt::guard(schedule_late_visitor);
        ScheduleLateNodeVisitor::Run(schedule_late_visitor, &raw mut (*this).schedule_root_nodes_);
    }

    // -----------------------------------------------------------------------------
    // Phase 6: Seal the final schedule.

    /// Phase 6: Seal the final schedule.
    pub unsafe fn SealFinalSchedule(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- SEAL FINAL SCHEDULE ------------------------------------\n".as_ptr(), rt::va!());
        }
        // Serialize the assembly order and reverse-post-order numbering.
        SpecialRPONumberer::SerializeRPOIntoSchedule((*this).special_rpo_);
        // Add collected nodes for basic blocks to their blocks in the right order.
        let mut block_num: i32 = 0;
        for nodes in rt::values(
            ZoneVector::<*mut ZoneVector<*mut Node>>::begin(&raw mut (*this).scheduled_nodes_),
            ZoneVector::<*mut ZoneVector<*mut Node>>::end(&raw mut (*this).scheduled_nodes_),
        ) {
            let id = BasicBlock_Id::FromInt(block_num);
            block_num = block_num.wrapping_add(1);
            let block = Schedule::GetBlockById((*this).schedule_, id);
            if !nodes.is_null() {
                let range_2 = base_Reversed_T_104_4e1c9::<*mut Node>(nodes);
                let mut begin_2 = range_2.base_begin_const_9c209();
                let end_2 = range_2.base_end_const_3780d();
                while __Cr_op_ne_T_T_222_178e3::<*mut Node>(begin_2, end_2) {
                    let node = *begin_2.__Cr_op_deref_const_71233();
                    Schedule::AddNode((*this).schedule_, block, node);
                    reverse_iterator::<*mut *mut Node>::__Cr_op_inc_a5871(&raw mut begin_2);
                }
            }
        }
    }

    // -----------------------------------------------------------------------------

    pub unsafe fn FuseFloatingControl(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- FUSE FLOATING CONTROL ----------------------------------\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_Schedule_0(
                    op_shl_i8_array_ref::<StdoutStream, 38>(
                        t_1.live(),
                        c"Schedule before control flow fusion:\n".as_ptr() as *const [i8; 38],
                    ),
                    (*this).schedule_,
                );
            }
        }
        // Iterate on phase 1: Build control-flow graph.
        CFGBuilder::Run_BasicBlock_ptr((*this).control_flow_builder_, block, node);
        // Iterate on phase 2: Compute special RPO and dominator tree.
        SpecialRPONumberer::UpdateSpecialRPO((*this).special_rpo_, block, Schedule::block((*this).schedule_, node));
        // TODO(turbofan): Currently "iterate on" means "re-run". Fix that.
        let mut b = BasicBlock::rpo_next(block);
        while !b.is_null() {
            BasicBlock::set_dominator_depth(b, -1);
            BasicBlock::set_dominator(b, std::ptr::null_mut::<BasicBlock>());
            b = BasicBlock::rpo_next(b);
        }
        Self::PropagateImmediateDominators(BasicBlock::rpo_next(block));
        // Iterate on phase 4: Schedule nodes early.
        // TODO(turbofan): The following loop gathering the propagation roots is a
        // temporary solution and should be merged into the rest of the scheduler as
        // soon as the approach settled for all floating loops.
        rt::local!(propagation_roots, ZoneVector<*mut Node>);
        ZoneVector::<*mut Node>::internal_ctor_T_c54d3(
            propagation_roots,
            &raw const (*(*this).control_flow_builder_).control_,
        );
        for control in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*(*this).control_flow_builder_).control_),
            ZoneVector::<*mut Node>::end(&raw mut (*(*this).control_flow_builder_).control_),
        ) {
            let range_2 = Node::uses(control);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.op_ne(end_2) {
                let use_ = begin_2.op_deref();
                if NodeProperties::IsPhi(use_) && Self::IsLive(this, use_) {
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(propagation_roots, &raw const use_);
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_2);
            }
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"propagation roots: ".as_ptr(), rt::va!());
            }
            for r in rt::values(
                ZoneVector::<*mut Node>::begin(propagation_roots),
                ZoneVector::<*mut Node>::end(propagation_roots),
            ) {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(c"#%d:%s ".as_ptr(), rt::va!(Node::id(r), Operator::mnemonic(Node::op(r))));
                }
            }
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"\n".as_ptr(), rt::va!());
            }
        }
        let mut schedule_early_visitor = ScheduleEarlyNodeVisitor::new((*this).zone_, this);
        let _schedule_early_visitor = rt::guard(&raw mut schedule_early_visitor);
        ScheduleEarlyNodeVisitor::Run(&raw mut schedule_early_visitor, propagation_roots);
        // Move previously planned nodes.
        // TODO(turbofan): Improve that by supporting bulk moves.
        ZoneVector::<*mut ZoneVector<*mut Node>>::internal_resize_usize_c82b9(
            &raw mut (*this).scheduled_nodes_,
            Schedule::BasicBlockCount((*this).schedule_),
        );
        Self::MovePlannedNodes(this, block, Schedule::block((*this).schedule_, node));
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_StdoutStream_Schedule_0(
                    op_shl_i8_array_ref::<StdoutStream, 37>(
                        t_2.live(),
                        c"Schedule after control flow fusion:\n".as_ptr() as *const [i8; 37],
                    ),
                    (*this).schedule_,
                );
            }
        }
    }

    pub unsafe fn MovePlannedNodes(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"Move planned nodes from id:%d to id:%d\n".as_ptr(),
                rt::va!(BasicBlock::id(from).ToInt(), BasicBlock::id(to).ToInt()),
            );
        }
        let from_nodes = *ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
            &raw mut (*this).scheduled_nodes_,
            BasicBlock::id(from).ToSize(),
        );
        let to_nodes = *ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
            &raw mut (*this).scheduled_nodes_,
            BasicBlock::id(to).ToSize(),
        );
        if from_nodes.is_null() {
            return;
        }
        for node in rt::values(ZoneVector::<*mut Node>::begin(from_nodes), ZoneVector::<*mut Node>::end(from_nodes)) {
            Schedule::SetBlockForNode((*this).schedule_, to, node);
        }
        if !to_nodes.is_null() {
            ZoneVector::<*mut Node>::internal_insert_T_T_T_332_debc1(
                to_nodes,
                ZoneVector::<*mut Node>::end(to_nodes),
                ZoneVector::<*mut Node>::begin(from_nodes),
                ZoneVector::<*mut Node>::end(from_nodes),
            );
            ZoneVector::<*mut Node>::internal_clear_b4641(from_nodes);
        } else {
            __Cr_swap_T_T_41_4e003::<*mut ZoneVector<*mut Node>>(
                ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
                    &raw mut (*this).scheduled_nodes_,
                    BasicBlock::id(from).ToSize(),
                ),
                ZoneVector::<*mut ZoneVector<*mut Node>>::op_index(
                    &raw mut (*this).scheduled_nodes_,
                    BasicBlock::id(to).ToSize(),
                ),
            );
        }
    }
}

/// Computes a schedule from a graph, placing nodes into basic blocks and
/// ordering the basic blocks in the special RPO order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler {
    pub zone_: *mut Zone,
    pub graph_: *mut TFGraph,
    pub schedule_: *mut Schedule,
    pub flags_: Flags<u32>,
    /// Per-block list of nodes in reverse.
    pub scheduled_nodes_: ZoneVector<*mut ZoneVector<*mut Node>>,
    /// Fixed root nodes seed the worklist.
    pub schedule_root_nodes_: ZoneVector<*mut Node>,
    /// Worklist of schedulable nodes.
    pub schedule_queue_: ZoneQueue<*mut Node>,
    /// Per-node data for all nodes.
    pub node_data_: ZoneVector<Scheduler_SchedulerData>,
    /// Builds basic blocks for controls.
    pub control_flow_builder_: *mut CFGBuilder,
    /// Special RPO numbering of blocks.
    pub special_rpo_: *mut SpecialRPONumberer,
    /// Control dependence equivalence.
    pub equivalence_: *mut ControlEquivalence,
    pub tick_counter_: *mut TickCounter,
    pub profile_data_: *const ProfileDataFromFile,
    pub common_dominator_cache_: ZoneMap_i32_e2e8,
}

impl rt::Destroy for Scheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scheduler) { Scheduler::dtor(this) }
}

impl Scheduler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMap_i32_e2e8::dtor(&raw mut (*this).common_dominator_cache_);
        ZoneQueue::<*mut Node>::dtor::<64, 64>(&raw mut (*this).schedule_queue_);
    }
}

/// Flags that control the mode of operation.
pub type Scheduler_Flag = u32;
impl Scheduler {
    pub const kNoFlags: Scheduler_Flag = 0;
    pub const kSplitNodes: Scheduler_Flag = 1 << 1;
    pub const kTempSchedule: Scheduler_Flag = 1 << 2;

    #[inline]
    pub unsafe fn profile_data(this: *const Self) -> *const ProfileDataFromFile { (*this).profile_data_ }
}

/// Placement of a node changes during scheduling. The placement state
/// transitions over time while the scheduler is choosing a position:
///
///                   +---------------------+-----+----> kFixed
///                  /                     /     /
///    kUnknown ----+------> kCoupled ----+     /
///                  \                         /
///                   +----> kSchedulable ----+--------> kScheduled
///
/// 1) InitializePlacement(): kUnknown -> kCoupled|kSchedulable|kFixed
/// 2) UpdatePlacement(): kCoupled|kSchedulable -> kFixed|kScheduled
///
/// We maintain the invariant that all nodes that are not reachable
/// from the end have kUnknown placement. After the PrepareUses phase runs,
/// also the opposite is true - all nodes with kUnknown placement are not
/// reachable from the end.
pub type Scheduler_Placement = u32;
impl Scheduler {
    pub const kUnknown: Scheduler_Placement = 0;
    pub const kSchedulable: Scheduler_Placement = 1;
    pub const kFixed: Scheduler_Placement = 2;
    pub const kCoupled: Scheduler_Placement = 3;
    pub const kScheduled: Scheduler_Placement = 4;
}

/// Per-node data tracked during scheduling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler_SchedulerData {
    /// Minimum legal RPO placement.
    pub minimum_block_: *mut BasicBlock,
    /// Number of unscheduled uses of this node.
    pub unscheduled_count_: i32,
    /// Whether the node is fixed, schedulable,
    /// coupled to another node, or not yet known.
    pub placement_: Scheduler_Placement,
}
