// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/scheduler.cc, src/compiler/scheduler.h

use crate::lib::__optional::optional::optional_i32;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::common_operator::BranchHintOf;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::node::{
    Edge, Node, Node_InputEdges, Node_InputEdges_iterator, Node_Inputs_const_iterator, Node_UseEdges_iterator,
    Node_Uses_const_iterator,
};
use crate::src::compiler::node_marker::NodeMarker_bool;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::flags::{base_Flags_Flag_u32_5cdde, base_op_and_Flags_Flag_u32_ref_Flag_9df99};
use crate::src::copies::base::iterator::base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_84fcf;
use crate::src::copies::base::logging::CmpEQImpl_Value_Value;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_a1886,
    __Cr_reverse_iterator_Node_ptr_ptr_ada73,
};
use crate::src::copies::lib::__optional::comparison::op_ne_i32_i32_0;
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_8500f,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_bec36, op_shl_StdoutStream_Schedule_0,
};
use crate::src::copies::lib::__utility::pair::{pair_BasicBlock_ptr_usize, pair_const_i32_BasicBlock_ptr};
use crate::src::copies::lib::__utility::swap::{swap_BasicBlock_ptr, swap_ZoneVector_Node_ptr_ptr};
use crate::src::copies::lib::deque::deque_BasicBlock_ptr_10e1;
use crate::src::copies::lib::map::{
    __map_iterator_57e9, __map_iterator_5e1c, map_BasicBlock_ptr_1fcb, map_i32_324c, map_i32_7ec7,
    op_eq___map_iterator_57e9_ref, op_eq___map_iterator_5e1c_ref,
};
use crate::src::copies::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::copies::lib::stack::stack_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneDeque_BasicBlock_ptr, ZoneMap_BasicBlock_ptr_Node_ptr, ZoneMap_i32_BasicBlock_ptr, ZoneMap_i32_e2e8,
    ZoneQueue_Node_ptr, ZoneStack_Node_ptr, ZoneVector_SchedulerData, ZoneVector_ZoneVector_Node_ptr_ptr,
    ZoneVector_pair_BasicBlock_ptr_usize, internal_ZoneVector_BasicBlock_ptr_6b328, internal_ZoneVector_LoopInfo_ae329,
    internal_ZoneVector_Node_ptr_45226, internal_ZoneVector_SpecialRPOStackFrame_c3b6b,
};

impl Scheduler {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        graph: *mut TFGraph,
        schedule: *mut Schedule,
        flags: base_Flags_Flag_u32_5cdde,
        node_count_hint: usize,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) {
        (*this).zone_ = zone;
        (*this).graph_ = graph;
        (*this).schedule_ = schedule;
        (*this).flags_ = flags;
        (*this).scheduled_nodes_ = ZoneVector_ZoneVector_Node_ptr_ptr::new(zone);
        (*this).schedule_root_nodes_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        (*this).schedule_queue_ = ZoneQueue_Node_ptr::new(zone);
        (*this).node_data_ = ZoneVector_SchedulerData::new(zone);
        (*this).tick_counter_ = tick_counter;
        (*this).profile_data_ = profile_data;
        ZoneMap_i32_e2e8::ctor(&raw mut (*this).common_dominator_cache_, zone);
        ZoneVector_SchedulerData::reserve(&raw mut (*this).node_data_, node_count_hint);
        ZoneVector_SchedulerData::resize(
            &raw mut (*this).node_data_,
            TFGraph::NodeCount(graph),
            &Self::DefaultSchedulerData(this),
        );
    }

    pub unsafe fn ComputeSchedule(
        zone: *mut Zone,
        graph: *mut TFGraph,
        flags: base_Flags_Flag_u32_5cdde,
        tick_counter: *mut TickCounter,
        profile_data: *const ProfileDataFromFile,
    ) -> *mut Schedule {
        let mut schedule_zone: *mut Zone =
            if base_op_and_Flags_Flag_u32_ref_Flag_9df99(flags, Self::kTempSchedule).to_u32() != 0 {
                zone
            } else {
                TFGraph::zone(graph)
            };
        // Reserve 10% more space for nodes if node splitting is enabled to try to
        // avoid resizing the vector since that would triple its zone memory usage.
        let node_hint_multiplier = if base_op_and_Flags_Flag_u32_ref_Flag_9df99(flags, Self::kSplitNodes).to_u32() != 0
        {
            1.1f64
        } else {
            1.0f64
        } as f32;
        let mut node_count_hint: usize = rt::f32_to_usize(node_hint_multiplier * TFGraph::NodeCount(graph) as f32);
        let schedule =
            Zone::New_Schedule_Zone_ptr_ref_usize_ref(schedule_zone, &raw mut schedule_zone, &raw mut node_count_hint);
        rt::large!(scheduler, Self);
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
        ZoneVector_SchedulerData::op_index(&raw mut (*this).node_data_, Node::id(node) as usize)
    }

    pub unsafe fn InitializePlacement(this: *mut Self, node: *mut Node) -> Scheduler_Placement {
        let data = Self::GetData(this, node);
        if (*data).placement_ as i32 == Self::kFixed as i32 {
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
                (*data).placement_ = if p as i32 == Self::kFixed as i32 { Self::kFixed } else { Self::kCoupled };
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

    pub unsafe fn IsLive(this: *mut Self, node: *mut Node) -> bool {
        Self::GetPlacement(this, node) as i32 != Self::kUnknown as i32
    }

    pub unsafe fn UpdatePlacement(this: *mut Self, node: *mut Node, placement: Scheduler_Placement) {
        let data = Self::GetData(this, node);
        if (*data).placement_ as i32 == Self::kUnknown as i32 {
            (*data).placement_ = placement;
            return;
        }
        match Node::opcode(node) {
            IrOpcode::kParameter => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kPhi | IrOpcode::kEffectPhi => {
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
                let mut begin_1: Node_Uses_const_iterator = range_1.begin();
                let end_1: Node_Uses_const_iterator = range_1.end();
                while begin_1.op_ne(end_1) {
                    let use_: *mut Node = begin_1.op_deref();
                    if Self::GetPlacement(this, use_) as i32 == Self::kCoupled as i32 {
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
            let edge: Edge = begin_2.op_deref();
            if op_ne_i32_i32_0(&edge.index(), &raw const coupled_control_edge) {
                Self::DecrementUnscheduledUseCount(this, edge.to(), node);
            }
            Node_InputEdges_iterator::op_inc(&raw mut begin_2);
        }
        (*data).placement_ = placement;
    }

    #[inline]
    pub unsafe fn GetCoupledControlEdge(this: *mut Self, node: *mut Node) -> optional_i32 {
        if Self::GetPlacement(this, node) as i32 == Self::kCoupled as i32 {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(NodeProperties::FirstControlIndex(node));
        }
        optional_i32::__Cr_new_c1160()
    }

    pub unsafe fn IncrementUnscheduledUseCount(this: *mut Self, mut node: *mut Node, from: *mut Node) {
        // Tracking use counts for fixed nodes is useless.
        if Self::GetPlacement(this, node) as i32 == Self::kFixed as i32 {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if Self::GetPlacement(this, node) as i32 == Self::kCoupled as i32 {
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
        if Self::GetPlacement(this, node) as i32 == Self::kFixed as i32 {
            return;
        }
        // Use count for coupled nodes is summed up on their control.
        if Self::GetPlacement(this, node) as i32 == Self::kCoupled as i32 {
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
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                &raw mut (*this).schedule_queue_.base,
                &raw const node,
            );
        }
    }
}

// Internal class to build a control flow graph (i.e the basic blocks and edges
// between them within a Schedule) from the node graph. Visits control edges of
// the graph backwards from an end node in order to find the connected control
// subgraph, needed for scheduling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFGBuilder {
    pub zone_: *mut Zone,
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub queued_: NodeMarker_bool,
    pub queue_: ZoneQueue_Node_ptr,
    pub control_: internal_ZoneVector_Node_ptr_45226,
    pub component_entry_: *mut Node,
    pub component_start_: *mut BasicBlock,
    pub component_end_: *mut BasicBlock,
}

impl CFGBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone_ = zone;
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*scheduler).schedule_;
        NodeMarker_bool::ctor(&raw mut (*this).queued_, (*scheduler).graph_, 2);
        (*this).queue_ = ZoneQueue_Node_ptr::new(zone);
        (*this).control_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        (*this).component_entry_ = std::ptr::null_mut::<Node>();
        (*this).component_start_ = std::ptr::null_mut::<BasicBlock>();
        (*this).component_end_ = std::ptr::null_mut::<BasicBlock>();
    }

    // Run the control flow graph construction algorithm by walking the graph
    // backwards from end through control edges, building and connecting the
    // basic blocks for control nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Self::ResetDataStructures(this);
        Self::Queue(this, TFGraph::end((*(*this).scheduler_).graph_));
        while !queue_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::front(&raw mut (*this).queue_.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut (*this).queue_.base);
            let max = NodeProperties::PastControlIndex(node);
            let mut i = NodeProperties::FirstControlIndex(node);
            while i < max {
                Self::Queue(this, Node::InputAt(node, i));
                i = i.wrapping_add(1);
            }
        }
        let mut i = internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).control_);
        while i != internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).control_) {
            Self::ConnectBlocks(this, *i);
            i = i.add(1);
        }
    }

    // Run the control flow graph construction for a minimal control-connected
    // component ending in {exit} and merge that component into an existing
    // control flow graph at the bottom of {block}.
    #[inline]
    pub unsafe fn Run_BasicBlock_ptr(this: *mut Self, block: *mut BasicBlock, exit: *mut Node) {
        Self::ResetDataStructures(this);
        Self::Queue(this, exit);
        (*this).component_entry_ = std::ptr::null_mut::<Node>();
        (*this).component_start_ = block;
        (*this).component_end_ = Schedule::block((*this).schedule_, exit);
        ControlEquivalence::Run((*(*this).scheduler_).equivalence_, exit);
        while !queue_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            let node = *queue_Node_ptr_ZoneDeque_Node_ptr::front(&raw mut (*this).queue_.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut (*this).queue_.base);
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
        let mut i = internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).control_);
        while i != internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).control_) {
            Self::ConnectBlocks(this, *i);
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
        if !NodeMarker_bool::Get(&raw mut (*this).queued_, node) {
            Self::BuildBlocks(this, node);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                &raw mut (*this).queue_.base,
                &raw const node,
            );
            NodeMarker_bool::Set(&raw mut (*this).queued_, node, true);
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*this).control_,
                &raw const node,
            );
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
        let successors =
            Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f((*this).zone_, successor_cnt);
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
            size_of::<[i8; 2]>(),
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
            size_of::<[i8; 2]>(),
        );
        let mut hint_from_profile: BranchHint = branch_hint::kNone;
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
        let successor_blocks = Zone::AllocateArray_BasicBlock_ptr_451e((*this).zone_, successor_count);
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
        let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
        let end_1: Node_Inputs_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let input: *mut Node = begin_1.op_deref();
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
        Node::opcode(node) as i32 == IrOpcode::kMerge as i32
            && node == Node::InputAt(TFGraph::end((*(*this).scheduler_).graph_), 0)
    }

    #[inline]
    pub unsafe fn IsSingleEntrySingleExitRegion(this: *const Self, entry: *mut Node, exit: *mut Node) -> bool {
        let entry_class = ControlEquivalence::ClassOf((*(*this).scheduler_).equivalence_, entry);
        let exit_class = ControlEquivalence::ClassOf((*(*this).scheduler_).equivalence_, exit);
        entry != exit && entry_class == exit_class
    }

    #[inline]
    pub unsafe fn ResetDataStructures(this: *mut Self) {
        internal_ZoneVector_Node_ptr_45226::clear(&raw mut (*this).control_);
    }
}

impl Scheduler {
    pub unsafe fn BuildCFG(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- CREATING CFG -------------------------------------------\n".as_ptr(), rt::va!());
        }
        // Instantiate a new control equivalence algorithm for the graph.
        (*this).equivalence_ = Zone::New_c72d((*this).zone_, &raw mut (*this).zone_, &raw mut (*this).graph_);
        // Build a control-flow graph for the main control-connected component that
        // is being spanned by the graph's start and end nodes.
        (*this).control_flow_builder_ = Zone::New_CFGBuilder_1439((*this).zone_, &raw mut (*this).zone_, &mut { this });
        CFGBuilder::Run((*this).control_flow_builder_);
        // Initialize per-block data.
        // Reserve an extra 10% to avoid resizing vector when fusing floating control.
        ZoneVector_ZoneVector_Node_ptr_ptr::reserve(
            &raw mut (*this).scheduled_nodes_,
            rt::f64_to_usize(Schedule::BasicBlockCount((*this).schedule_) as f64 * 1.1),
        );
        ZoneVector_ZoneVector_Node_ptr_ptr::resize(
            &raw mut (*this).scheduled_nodes_,
            Schedule::BasicBlockCount((*this).schedule_),
        );
    }
}

// Compute the special reverse-post-order block ordering, which is essentially
// a RPO of the graph where loop bodies are contiguous. Properties:
// 1. If block A is a predecessor of B, then A appears before B in the order,
//    unless B is a loop header and A is in the loop headed at B
//    (i.e. A -> B is a backedge).
// => If block A dominates block B, then A appears before B in the order.
// => If block A is a loop header, A appears before all blocks in the loop
//    headed at A.
// 2. All loops are contiguous in the order (i.e. no intervening blocks that
//    do not belong to the loop.)
// Note a simple RPO traversal satisfies (1) but not (2).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPONumberer {
    pub zone_: *mut Zone,
    pub schedule_: *mut Schedule,
    pub order_: *mut BasicBlock,
    pub beyond_end_: *mut BasicBlock,
    pub loops_: internal_ZoneVector_LoopInfo_ae329,
    pub backedges_: ZoneVector_pair_BasicBlock_ptr_usize,
    pub stack_: internal_ZoneVector_SpecialRPOStackFrame_c3b6b,
    pub previous_block_count_: usize,
    pub empty_: internal_ZoneVector_BasicBlock_ptr_6b328,
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, schedule: *mut Schedule) {
        (*this).zone_ = zone;
        (*this).schedule_ = schedule;
        (*this).order_ = std::ptr::null_mut::<BasicBlock>();
        (*this).beyond_end_ = std::ptr::null_mut::<BasicBlock>();
        (*this).loops_ = internal_ZoneVector_LoopInfo_ae329::new(zone);
        (*this).backedges_ = ZoneVector_pair_BasicBlock_ptr_usize::new(zone);
        (*this).stack_ = internal_ZoneVector_SpecialRPOStackFrame_c3b6b::new(zone);
        (*this).previous_block_count_ = 0;
        (*this).empty_ = internal_ZoneVector_BasicBlock_ptr_6b328::new_usize(0, zone);
    }

    // Computes the special reverse-post-order for the main control flow graph,
    // that is for the graph spanned between the schedule's start and end blocks.
    #[inline]
    pub unsafe fn ComputeSpecialRPO(this: *mut Self) {
        Self::ComputeAndInsertSpecialRPO(this, Schedule::start((*this).schedule_), Schedule::end((*this).schedule_));
    }

    // Computes the special reverse-post-order for a partial control flow graph,
    // that is for the graph spanned between the given {entry} and {end} blocks,
    // then updates the existing ordering with this new information.
    #[inline]
    pub unsafe fn UpdateSpecialRPO(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        Self::ComputeAndInsertSpecialRPO(this, entry, end);
    }

    // Serialize the previously computed order as a special reverse-post-order
    // numbering for basic blocks into the final schedule.
    #[inline]
    pub unsafe fn SerializeRPOIntoSchedule(this: *mut Self) {
        let mut number: i32 = 0;
        let mut b = (*this).order_;
        while !b.is_null() {
            BasicBlock::set_rpo_number(b, number);
            number = number.wrapping_add(1);
            internal_ZoneVector_BasicBlock_ptr_6b328::push_back(Schedule::rpo_order((*this).schedule_), &raw const b);
            b = BasicBlock::rpo_next(b);
        }
        BasicBlock::set_rpo_number(Self::BeyondEndSentinel(this), number);
    }

    #[inline]
    pub unsafe fn GetOutgoingBlocks(
        this: *mut Self,
        block: *mut BasicBlock,
    ) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        if Self::HasLoopNumber(block) {
            let loop_: *const SpecialRPONumberer_LoopInfo = internal_ZoneVector_LoopInfo_ae329::op_index(
                &raw mut (*this).loops_,
                Self::GetLoopNumber(block) as usize,
            );
            if !(*loop_).outgoing.is_null() {
                return (*loop_).outgoing;
            }
        }
        &raw const (*this).empty_
    }

    #[inline]
    pub unsafe fn HasLoopBlocks(this: *const Self) -> bool {
        !internal_ZoneVector_LoopInfo_ae329::empty(&raw const (*this).loops_)
    }

    // Numbering for BasicBlock::rpo_number for this block traversal:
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
    pub outgoing: *mut internal_ZoneVector_BasicBlock_ptr_6b328,
    pub members: *mut BitVector,
    pub prev: *mut SpecialRPONumberer_LoopInfo,
    pub end: *mut BasicBlock,
    pub start: *mut BasicBlock,
}

impl SpecialRPONumberer_LoopInfo {
    #[inline]
    pub unsafe fn AddOutgoing(this: *mut Self, mut zone: *mut Zone, block: *mut BasicBlock) {
        if (*this).outgoing.is_null() {
            (*this).outgoing = Zone::New_75c3(zone, &raw mut zone);
        }
        internal_ZoneVector_BasicBlock_ptr_6b328::push_back((*this).outgoing, &raw const block);
    }
}

impl SpecialRPONumberer {
    #[inline]
    pub unsafe fn Push(this: *mut Self, depth: i32, child: *mut BasicBlock, unvisited: i32) -> i32 {
        if BasicBlock::rpo_number(child) == unvisited {
            (*internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(&raw mut (*this).stack_, depth as usize))
                .block = child;
            (*internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(&raw mut (*this).stack_, depth as usize))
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

    // We only need this special sentinel because some tests use the schedule's
    // end block in actual control flow (e.g. with end having successors).
    #[inline]
    pub unsafe fn BeyondEndSentinel(this: *mut Self) -> *mut BasicBlock {
        if (*this).beyond_end_.is_null() {
            let mut id = BasicBlock_Id::FromInt(-1);
            (*this).beyond_end_ = Zone::New_BasicBlock_Zone_ptr_Id_ref(
                Schedule::zone((*this).schedule_),
                &mut Schedule::zone((*this).schedule_),
                &raw mut id,
            );
        }
        (*this).beyond_end_
    }

    // Compute special RPO for the control flow graph between {entry} and {end},
    // mutating any existing order so that the result is still valid.
    #[inline]
    pub unsafe fn ComputeAndInsertSpecialRPO(this: *mut Self, entry: *mut BasicBlock, end: *mut BasicBlock) {
        let _cmp =
            CmpEQImpl_i32_i32(Self::kBlockUnvisited1, BasicBlock::loop_number(Schedule::start((*this).schedule_)));
        rt::check!(_cmp, V8_Fatal, c"kBlockUnvisited1 == schedule_->start()->loop_number()");
        let _cmp =
            CmpEQImpl_i32_i32(Self::kBlockUnvisited1, BasicBlock::rpo_number(Schedule::start((*this).schedule_)));
        rt::check!(_cmp, V8_Fatal, c"kBlockUnvisited1 == schedule_->start()->rpo_number()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            internal_ZoneVector_BasicBlock_ptr_6b328::size(Schedule::rpo_order((*this).schedule_)) as i32,
        );
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(schedule_->rpo_order()->size())");
        // Find correct insertion point within existing order.
        let insertion_point = BasicBlock::rpo_next(entry);
        let mut order = insertion_point;
        internal_ZoneVector_SpecialRPOStackFrame_c3b6b::resize(
            &raw mut (*this).stack_,
            Schedule::BasicBlockCount((*this).schedule_).wrapping_sub((*this).previous_block_count_),
        );
        (*this).previous_block_count_ = Schedule::BasicBlockCount((*this).schedule_);
        let mut stack_depth = Self::Push(this, 0, entry, Self::kBlockUnvisited1);
        let mut num_loops = internal_ZoneVector_LoopInfo_ae329::size(&raw const (*this).loops_) as i32;
        while stack_depth > 0 {
            let current: i32 = stack_depth.wrapping_sub(1);
            let frame =
                internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(&raw mut (*this).stack_, current as usize);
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
                    ZoneVector_pair_BasicBlock_ptr_usize::push_back(
                        &raw mut (*this).backedges_,
                        &mut pair_BasicBlock_ptr_usize::new_BasicBlock_ptr_ref_usize_0(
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
        if num_loops > internal_ZoneVector_LoopInfo_ae329::size(&raw const (*this).loops_) as i32 {
            // Otherwise, compute the loop information from the backedges in order
            // to perform a traversal that groups loop bodies together.
            Self::ComputeLoopInfo(this, &raw mut (*this).stack_, num_loops as usize, &raw mut (*this).backedges_);
            // Initialize the "loop stack". Note the entry could be a loop header.
            let mut loop_: *mut SpecialRPONumberer_LoopInfo = if Self::HasLoopNumber(entry) {
                internal_ZoneVector_LoopInfo_ae329::op_index(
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
                let frame = internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(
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
                        (*loop_).start = Self::PushFront(this, order, block);
                        order = (*loop_).end;
                        BasicBlock::set_rpo_number(block, Self::kBlockVisited2);
                        // Pop the loop stack and continue visiting outgoing edges within
                        // the context of the outer loop, if any.
                        loop_ = (*loop_).prev;
                    }
                    // Use the next outgoing edge if there are any.
                    let outgoing_index: usize = (*frame).index.wrapping_sub(BasicBlock::SuccessorCount(block));
                    let info = internal_ZoneVector_LoopInfo_ae329::op_index(
                        &raw mut (*this).loops_,
                        Self::GetLoopNumber(block) as usize,
                    );
                    if block != entry
                        && !(*info).outgoing.is_null()
                        && outgoing_index < internal_ZoneVector_BasicBlock_ptr_6b328::size((*info).outgoing)
                    {
                        succ = *internal_ZoneVector_BasicBlock_ptr_6b328::at((*info).outgoing, outgoing_index);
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
                            let next = internal_ZoneVector_LoopInfo_ae329::op_index(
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
                        let info = internal_ZoneVector_LoopInfo_ae329::op_index(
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
            loop_depth = loop_depth.wrapping_sub(1);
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
                current_loop = internal_ZoneVector_LoopInfo_ae329::op_index(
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

    // Computes loop membership from the backedges of the control flow graph.
    #[inline]
    pub unsafe fn ComputeLoopInfo(
        this: *mut Self,
        queue: *mut internal_ZoneVector_SpecialRPOStackFrame_c3b6b,
        num_loops: usize,
        backedges: *mut ZoneVector_pair_BasicBlock_ptr_usize,
    ) {
        // Extend existing loop membership vectors.
        for loop_ in rt::each(
            internal_ZoneVector_LoopInfo_ae329::begin(&raw mut (*this).loops_),
            internal_ZoneVector_LoopInfo_ae329::end(&raw mut (*this).loops_),
        ) {
            BitVector::Resize((*loop_).members, Schedule::BasicBlockCount((*this).schedule_) as i32, (*this).zone_);
        }
        // Extend loop information vector.
        internal_ZoneVector_LoopInfo_ae329::resize(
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
            if (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).header.is_null() {
                (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).header = header;
                (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).members =
                    Zone::New_BitVector_i32_Zone_ptr_ref(
                        (*this).zone_,
                        &mut (Schedule::BasicBlockCount((*this).schedule_) as i32),
                        &raw mut (*this).zone_,
                    );
            }
            let mut queue_length: i32 = 0;
            if member != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                if !BitVector::Contains(
                    (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).members,
                    BasicBlock::id(member).ToInt(),
                ) {
                    BitVector::Add(
                        (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).members,
                        BasicBlock::id(member).ToInt(),
                    );
                }
                let v_1 = queue_length;
                queue_length = v_1.wrapping_add(1);
                (*internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(queue, v_1 as usize)).block = member;
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while queue_length > 0 {
                queue_length = queue_length.wrapping_sub(1);
                let block =
                    (*internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(queue, queue_length as usize)).block;
                let mut j: usize = 0;
                while j < BasicBlock::PredecessorCount(block) {
                    let pred = BasicBlock::PredecessorAt(block, j);
                    if pred != header {
                        if !BitVector::Contains(
                            (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num)).members,
                            BasicBlock::id(pred).ToInt(),
                        ) {
                            BitVector::Add(
                                (*internal_ZoneVector_LoopInfo_ae329::op_index(&raw mut (*this).loops_, loop_num))
                                    .members,
                                BasicBlock::id(pred).ToInt(),
                            );
                            let v_2 = queue_length;
                            queue_length = v_2.wrapping_add(1);
                            (*internal_ZoneVector_SpecialRPOStackFrame_c3b6b::op_index(queue, v_2 as usize)).block =
                                pred;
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
    pub unsafe fn ComputeSpecialRPO(
        zone: *mut Zone,
        schedule: *mut Schedule,
    ) -> *mut internal_ZoneVector_BasicBlock_ptr_6b328 {
        rt::large!(numberer, SpecialRPONumberer);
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
        (*this).special_rpo_ = Zone::New_eb79((*this).zone_, &raw mut (*this).zone_, &raw mut (*this).schedule_);
        SpecialRPONumberer::ComputeSpecialRPO((*this).special_rpo_);
    }

    pub unsafe fn GetCommonDominatorIfCached(
        this: *mut Self,
        b1: *mut BasicBlock,
        b2: *mut BasicBlock,
    ) -> *mut BasicBlock {
        let entry1 = map_i32_324c::find(&raw mut (*this).common_dominator_cache_.base, &BasicBlock::id(b1).ToInt());
        if op_eq___map_iterator_5e1c_ref(entry1, map_i32_324c::end(&raw mut (*this).common_dominator_cache_.base)) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        let entry2 = map_i32_7ec7::find(
            (*__map_iterator_5e1c::op_arrow(&raw const entry1)).second as *mut map_i32_7ec7,
            &BasicBlock::id(b2).ToInt(),
        );
        if op_eq___map_iterator_57e9_ref(
            entry2,
            map_i32_7ec7::end((*__map_iterator_5e1c::op_arrow(&raw const entry1)).second as *mut map_i32_7ec7),
        ) {
            return std::ptr::null_mut::<BasicBlock>();
        }
        (*__map_iterator_57e9::op_arrow(&raw const entry2)).second
    }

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
        let depth_difference: i32 = BasicBlock::dominator_depth(b1).wrapping_sub(BasicBlock::dominator_depth(b2));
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
        }
        // If it'd be a long walk, take the bus instead (i.e. use the cache).
        // To keep memory consumption low, there'll be a bus stop every 64 blocks.
        // First, walk to the nearest bus stop.
        if BasicBlock::dominator_depth(b1) < BasicBlock::dominator_depth(b2) {
            swap_BasicBlock_ptr(&raw mut b1, &raw mut b2);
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
        let kMaxNewCacheEntries: i32 = 2 * 50;
        // This array stores a flattened list of pairs, e.g. if after finding the
        // {result}, we want to cache [(B11, B12) -> result, (B21, B22) -> result],
        // then we store [11, 12, 21, 22] here.
        rt::large!(new_cache_entries, [i32; 100]);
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
            let mut mapping = std::ptr::null_mut::<ZoneMap_i32_BasicBlock_ptr>();
            let entry = map_i32_324c::find(&raw mut (*this).common_dominator_cache_.base, &raw const id1);
            if op_eq___map_iterator_5e1c_ref(entry, map_i32_324c::end(&raw mut (*this).common_dominator_cache_.base)) {
                mapping = Zone::New_ade4((*this).zone_, &raw mut (*this).zone_);
                *map_i32_324c::op_index(&raw mut (*this).common_dominator_cache_.base, &raw const id1) = mapping;
            } else {
                mapping = (*__map_iterator_5e1c::op_arrow(&raw const entry)).second;
            }
            map_i32_7ec7::insert(
                mapping as *mut map_i32_7ec7,
                &mut pair_const_i32_BasicBlock_ptr::new_i32_ref_BasicBlock_ptr_ref_0(id2, result),
            );
        }
        result
    }

    pub unsafe fn PropagateImmediateDominators(mut block: *mut BasicBlock) {
        while !block.is_null() {
            let mut pred = internal_ZoneVector_BasicBlock_ptr_6b328::begin(BasicBlock::predecessors(block));
            let end = internal_ZoneVector_BasicBlock_ptr_6b328::end(BasicBlock::predecessors(block));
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
                    if !(BasicBlock::dominator_depth(*pred) > 3
                        && (BasicBlock::dominator(BasicBlock::dominator(*pred)) == cache
                            || BasicBlock::dominator(BasicBlock::dominator(BasicBlock::dominator(*pred))) == cache))
                    {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareUsesVisitor {
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub graph_: *mut TFGraph,
    pub visited_: BitVector,
    pub stack_: ZoneStack_Node_ptr,
}

impl rt::Destroy for PrepareUsesVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareUsesVisitor) { PrepareUsesVisitor::dtor(this) }
}

impl PrepareUsesVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStack_Node_ptr::dtor(&raw mut (*this).stack_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, scheduler: *mut Scheduler, graph: *mut TFGraph, zone: *mut Zone) {
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*scheduler).schedule_;
        (*this).graph_ = graph;
        BitVector::ctor_i32(&raw mut (*this).visited_, TFGraph::NodeCount((*this).graph_) as i32, zone);
        (*this).stack_ = ZoneStack_Node_ptr::new(zone);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Self::InitializePlacement(this, TFGraph::end((*this).graph_));
        while !stack_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const (*this).stack_.base) {
            let node = *stack_Node_ptr_ZoneDeque_Node_ptr::top(&raw mut (*this).stack_.base);
            stack_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut (*this).stack_.base);
            Self::VisitInputs(this, node);
        }
    }

    #[inline]
    pub unsafe fn InitializePlacement(this: *mut Self, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"Pre #%d:%s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        if Scheduler::InitializePlacement((*this).scheduler_, node) as i32 == Scheduler::kFixed as i32 {
            // Fixed nodes are always roots for schedule late.
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*(*this).scheduler_).schedule_root_nodes_,
                &raw const node,
            );
            if !Schedule::IsScheduled((*this).schedule_, node) {
                if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                    PrintF(
                        c"Scheduling fixed position node #%d:%s\n".as_ptr(),
                        rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                    );
                }
                let opcode = Node::opcode(node);
                let block: *mut BasicBlock = if opcode as i32 == IrOpcode::kParameter as i32 {
                    Schedule::start((*this).schedule_)
                } else {
                    Schedule::block((*this).schedule_, NodeProperties::GetControlInput(node, 0))
                };
                Schedule::AddNode((*this).schedule_, block, node);
            }
        }
        stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_366ee(&raw mut (*this).stack_.base, &raw const node);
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
            let edge: Edge = begin_1.op_deref();
            let to: *mut Node = edge.to();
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
        rt::large!(prepare_uses, PrepareUsesVisitor);
        PrepareUsesVisitor::ctor(prepare_uses, this, (*this).graph_, (*this).zone_);
        let _prepare_uses = rt::guard(prepare_uses);
        PrepareUsesVisitor::Run(prepare_uses);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleEarlyNodeVisitor {
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub queue_: ZoneQueue_Node_ptr,
}

impl rt::Destroy for ScheduleEarlyNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleEarlyNodeVisitor) { ScheduleEarlyNodeVisitor::dtor(this) }
}

impl ScheduleEarlyNodeVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneQueue_Node_ptr::dtor(&raw mut (*this).queue_); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, scheduler: *mut Scheduler) -> Self {
        Self { scheduler_: scheduler, schedule_: (*scheduler).schedule_, queue_: ZoneQueue_Node_ptr::new(zone) }
    }

    // Run the schedule early algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self, roots: *mut internal_ZoneVector_Node_ptr_45226) {
        let range_1: *mut internal_ZoneVector_Node_ptr_45226 = roots;
        for root in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(range_1),
            internal_ZoneVector_Node_ptr_45226::end(range_1),
        ) {
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                &raw mut (*this).queue_.base,
                &raw const root,
            );
        }
        while !queue_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const (*this).queue_.base) {
            TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
            Self::VisitNode(this, *queue_Node_ptr_ZoneDeque_Node_ptr::front(&raw mut (*this).queue_.base));
            queue_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut (*this).queue_.base);
        }
    }

    // Visits one node from the queue and propagates its current schedule early
    // position to all uses. This in turn might push more nodes onto the queue.
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        let data = Scheduler::GetData((*this).scheduler_, node);
        // Fixed nodes already know their schedule early position.
        if Scheduler::GetPlacement((*this).scheduler_, node) as i32 == Scheduler::kFixed as i32 {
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
        let range_1 = Node::uses(node);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: *mut Node = begin_1.op_deref();
            if Scheduler::IsLive((*this).scheduler_, use_) {
                Self::PropagateMinimumPositionToNode(this, (*data).minimum_block_, use_);
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    // Propagates {block} as another minimum position into the given {node}. This
    // has the net effect of computing the minimum dominator block of {node} that
    // still post-dominates all inputs to {node} when the queue is processed.
    #[inline]
    pub unsafe fn PropagateMinimumPositionToNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        let data = Scheduler::GetData((*this).scheduler_, node);
        // No need to propagate to fixed node, it's guaranteed to be a root.
        if Scheduler::GetPlacement((*this).scheduler_, node) as i32 == Scheduler::kFixed as i32 {
            return;
        }
        // Coupled nodes influence schedule early position of their control.
        if Scheduler::GetPlacement((*this).scheduler_, node) as i32 == Scheduler::kCoupled as i32 {
            let control = NodeProperties::GetControlInput(node, 0);
            Self::PropagateMinimumPositionToNode(this, block, control);
        }
        if BasicBlock::dominator_depth(block) > BasicBlock::dominator_depth((*data).minimum_block_) {
            (*data).minimum_block_ = block;
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                &raw mut (*this).queue_.base,
                &raw const node,
            );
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
                internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).schedule_root_nodes_),
                internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).schedule_root_nodes_),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleLateNodeVisitor {
    pub zone_: *mut Zone,
    pub scheduler_: *mut Scheduler,
    pub schedule_: *mut Schedule,
    pub marked_: BitVector,
    pub marking_queue_: ZoneDeque_BasicBlock_ptr,
}

impl rt::Destroy for ScheduleLateNodeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScheduleLateNodeVisitor) { ScheduleLateNodeVisitor::dtor(this) }
}

impl ScheduleLateNodeVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_BasicBlock_ptr::dtor(&raw mut (*this).marking_queue_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, scheduler: *mut Scheduler) {
        (*this).zone_ = zone;
        (*this).scheduler_ = scheduler;
        (*this).schedule_ = (*(*this).scheduler_).schedule_;
        BitVector::ctor(&raw mut (*this).marked_);
        (*this).marking_queue_ = ZoneDeque_BasicBlock_ptr::new((*scheduler).zone_);
    }

    // Run the schedule late algorithm on a set of fixed root nodes.
    #[inline]
    pub unsafe fn Run(this: *mut Self, roots: *mut internal_ZoneVector_Node_ptr_45226) {
        let range_1: *mut internal_ZoneVector_Node_ptr_45226 = roots;
        for root in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(range_1),
            internal_ZoneVector_Node_ptr_45226::end(range_1),
        ) {
            Self::ProcessQueue(this, root);
        }
    }

    #[inline]
    pub unsafe fn ProcessQueue(this: *mut Self, root: *mut Node) {
        let queue: *mut ZoneQueue_Node_ptr = &raw mut (*(*this).scheduler_).schedule_queue_;
        let range_1 = Node::inputs(root);
        let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
        let end_1: Node_Inputs_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut node: *mut Node = begin_1.op_deref();
                // Don't schedule coupled nodes on their own.
                if Scheduler::GetPlacement((*this).scheduler_, node) as i32 == Scheduler::kCoupled as i32 {
                    node = NodeProperties::GetControlInput(node, 0);
                }
                // Test schedulability condition by looking at unscheduled use count.
                if (*Scheduler::GetData((*this).scheduler_, node)).unscheduled_count_ != 0 {
                    break 'next;
                }
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
                    queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr,
                    &raw const node,
                );
                loop {
                    TickCounter::TickAndMaybeEnterSafepoint((*(*this).scheduler_).tick_counter_);
                    let n = *queue_Node_ptr_ZoneDeque_Node_ptr::front(queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr);
                    queue_Node_ptr_ZoneDeque_Node_ptr::pop(queue as *mut queue_Node_ptr_ZoneDeque_Node_ptr);
                    Self::VisitNode(this, n);
                    if queue_Node_ptr_ZoneDeque_Node_ptr::empty(queue as *const queue_Node_ptr_ZoneDeque_Node_ptr) {
                        break;
                    }
                }
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
    }

    // Visits one node from the queue of schedulable nodes and determines its
    // schedule late position. Also hoists nodes out of loops to find a more
    // optimal scheduling position.
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node) {
        // Don't schedule nodes that are already scheduled.
        if Schedule::IsScheduled((*this).schedule_, node) {
            return;
        }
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
        } else if base_op_and_Flags_Flag_u32_ref_Flag_9df99((*(*this).scheduler_).flags_, Scheduler::kSplitNodes)
            .to_u32()
            != 0
        {
            // Split the {node} if beneficial and return the new {block} for it.
            block = Self::SplitNode(this, block, node);
        }
        // Schedule the node or a floating control structure.
        if IrOpcode::IsMergeOpcode(Node::opcode(node)) {
            Self::ScheduleFloatingControl(this, block, node);
        } else if Node::opcode(node) as i32 == IrOpcode::kFinishRegion as i32 {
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

    // Mark {block} and push its non-marked predecessor on the marking queue.
    #[inline]
    pub unsafe fn MarkBlock(this: *mut Self, block: *mut BasicBlock) {
        Self::Mark(this, block);
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(block);
        for pred_block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
        ) {
            if Self::IsMarked(this, pred_block) {
                continue;
            }
            deque_BasicBlock_ptr_10e1::push_back(&raw mut (*this).marking_queue_.base, &raw const pred_block);
        }
    }

    #[inline]
    pub unsafe fn SplitNode(this: *mut Self, mut block: *mut BasicBlock, node: *mut Node) -> *mut BasicBlock {
        // For now, we limit splitting to pure nodes.
        if !Operator::HasProperty(Node::op(node), Operator::kPure) {
            return block;
        }
        // TODO(titzer): fix the special case of splitting of projections.
        if Node::opcode(node) as i32 == IrOpcode::kProjection as i32 {
            return block;
        }
        if BasicBlock::SuccessorCount(block) < 2 {
            return block;
        }
        BitVector::Clear(&raw mut (*this).marked_);
        let new_size = Schedule::BasicBlockCount((*this).schedule_).wrapping_add(1) as i32;
        if BitVector::length(&raw const (*this).marked_) < new_size {
            BitVector::Resize(&raw mut (*this).marked_, new_size, (*(*this).scheduler_).zone_);
        }
        // Check if the {node} has uses in {block}.
        let range_1 = Node::use_edges(node);
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let mut edge: Edge = begin_1.op_deref();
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
                    deque_BasicBlock_ptr_10e1::clear(&raw mut (*this).marking_queue_.base);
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
                let top_block = *deque_BasicBlock_ptr_10e1::front(&raw mut (*this).marking_queue_.base);
                deque_BasicBlock_ptr_10e1::pop_front(&raw mut (*this).marking_queue_.base);
                if Self::IsMarked(this, top_block) {
                    break 'next;
                }
                let mut marked: bool = true;
                if BasicBlock::loop_depth(top_block) == BasicBlock::loop_depth(block) {
                    let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(top_block);
                    for successor in rt::values(
                        internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
                        internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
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
            if deque_BasicBlock_ptr_10e1::empty(&raw const (*this).marking_queue_.base) {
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
        let mut dominators = rt::room!(ZoneMap_BasicBlock_ptr_Node_ptr);
        ZoneMap_BasicBlock_ptr_Node_ptr::ctor(&raw mut dominators, (*(*this).scheduler_).zone_);
        let _dominators = rt::guard(&raw mut dominators);
        let range_3 = Node::use_edges(node);
        let mut begin_3: Node_UseEdges_iterator = range_3.begin();
        let end_3: Node_UseEdges_iterator = range_3.end();
        while begin_3.op_ne(end_3) {
            'next: {
                let mut edge: Edge = begin_3.op_deref();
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
                let use_node: *mut *mut Node =
                    map_BasicBlock_ptr_1fcb::op_index(&raw mut dominators.base, &raw const use_block);
                if (*use_node).is_null() {
                    if map_BasicBlock_ptr_1fcb::size(&raw const dominators.base) == 1 {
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
                        queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_877c5(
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
            let range_1: *const internal_ZoneVector_BasicBlock_ptr_6b328 =
                SpecialRPONumberer::GetOutgoingBlocks((*(*this).scheduler_).special_rpo_, header_block);
            for outgoing_block in rt::values(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(range_1),
                internal_ZoneVector_BasicBlock_ptr_6b328::end_const(range_1),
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
        let mut begin_1: Node_UseEdges_iterator = range_1.begin();
        let end_1: Node_UseEdges_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge: Edge = begin_1.op_deref();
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
        let use_: *mut Node = edge.from();
        if IrOpcode::IsPhiOpcode(Node::opcode(use_)) {
            // If the use is from a coupled (i.e. floating) phi, compute the common
            // dominator of its uses. This will not recurse more than one level.
            if Scheduler::GetPlacement((*this).scheduler_, use_) as i32 == Scheduler::kCoupled as i32 {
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
            if Scheduler::GetPlacement((*this).scheduler_, use_) as i32 == Scheduler::kFixed as i32 {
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
            if Scheduler::GetPlacement((*this).scheduler_, use_) as i32 == Scheduler::kFixed as i32 {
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
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kFinishRegion, Node::opcode(region_end));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kFinishRegion == region_end->opcode()");
        Self::ScheduleNode(this, block, region_end);
        // Schedule the chain.
        let mut node = NodeProperties::GetEffectInput(region_end, 0);
        while Node::opcode(node) as i32 != IrOpcode::kBeginRegion as i32 {
            Self::ScheduleNode(this, block, node);
            node = NodeProperties::GetEffectInput(node, 0);
        }
        Self::ScheduleNode(this, block, node);
    }

    #[inline]
    pub unsafe fn ScheduleNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        Schedule::PlanNode((*this).schedule_, block, node);
        let block_id: usize = BasicBlock::id(block).ToSize();
        if (*ZoneVector_ZoneVector_Node_ptr_ptr::op_index(&raw mut (*(*this).scheduler_).scheduled_nodes_, block_id))
            .is_null()
        {
            *ZoneVector_ZoneVector_Node_ptr_ptr::op_index(&raw mut (*(*this).scheduler_).scheduled_nodes_, block_id) =
                Zone::New_ZoneVector_Node_ptr_Zone_ptr_ref((*this).zone_, &raw mut (*this).zone_);
        }
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
            *ZoneVector_ZoneVector_Node_ptr_ptr::op_index(&raw mut (*(*this).scheduler_).scheduled_nodes_, block_id),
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
        ZoneVector_SchedulerData::resize(
            &raw mut (*(*this).scheduler_).node_data_,
            Node::id(copy).wrapping_add(1) as usize,
            &Scheduler::DefaultSchedulerData((*this).scheduler_),
        );
        *ZoneVector_SchedulerData::op_index(&raw mut (*(*this).scheduler_).node_data_, Node::id(copy) as usize) =
            *ZoneVector_SchedulerData::op_index(&raw mut (*(*this).scheduler_).node_data_, Node::id(node) as usize);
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
                internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).schedule_root_nodes_),
                internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).schedule_root_nodes_),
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
        rt::large!(schedule_late_visitor, ScheduleLateNodeVisitor);
        ScheduleLateNodeVisitor::ctor(schedule_late_visitor, (*this).zone_, this);
        let _schedule_late_visitor = rt::guard(schedule_late_visitor);
        ScheduleLateNodeVisitor::Run(schedule_late_visitor, &raw mut (*this).schedule_root_nodes_);
    }

    pub unsafe fn SealFinalSchedule(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- SEAL FINAL SCHEDULE ------------------------------------\n".as_ptr(), rt::va!());
        }
        // Serialize the assembly order and reverse-post-order numbering.
        SpecialRPONumberer::SerializeRPOIntoSchedule((*this).special_rpo_);
        // Add collected nodes for basic blocks to their blocks in the right order.
        let mut block_num: i32 = 0;
        for nodes in rt::values(
            ZoneVector_ZoneVector_Node_ptr_ptr::begin(&raw mut (*this).scheduled_nodes_),
            ZoneVector_ZoneVector_Node_ptr_ptr::end(&raw mut (*this).scheduled_nodes_),
        ) {
            let id = BasicBlock_Id::FromInt(block_num);
            block_num = block_num.wrapping_add(1);
            let block = Schedule::GetBlockById((*this).schedule_, id);
            if !nodes.is_null() {
                let range_2 = base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_84fcf(nodes);
                let mut begin_2: __Cr_reverse_iterator_Node_ptr_ptr_ada73 = range_2.begin();
                let end_2: __Cr_reverse_iterator_Node_ptr_ptr_ada73 = range_2.end();
                while __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_a1886(
                    begin_2, end_2,
                ) {
                    let node = *begin_2.op_deref();
                    Schedule::AddNode((*this).schedule_, block, node);
                    __Cr_reverse_iterator_Node_ptr_ptr_ada73::op_inc(&raw mut begin_2);
                }
            }
        }
    }

    pub unsafe fn FuseFloatingControl(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- FUSE FLOATING CONTROL ----------------------------------\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_Schedule_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_8500f(
                        t_1.live(),
                        c"Schedule before control flow fusion:\n".as_ptr() as *const [i8; 38],
                    ),
                    (*this).schedule_,
                )
            };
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
        let mut propagation_roots = rt::room!(internal_ZoneVector_Node_ptr_45226);
        internal_ZoneVector_Node_ptr_45226::internal_ctor_ZoneVector_Node_ptr_ref_177c5(
            &raw mut propagation_roots,
            &raw const (*(*this).control_flow_builder_).control_,
        );
        let range_1: *mut internal_ZoneVector_Node_ptr_45226 = &raw mut (*(*this).control_flow_builder_).control_;
        for control in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(range_1),
            internal_ZoneVector_Node_ptr_45226::end(range_1),
        ) {
            let range_2 = Node::uses(control);
            let mut begin_2: Node_Uses_const_iterator = range_2.begin();
            let end_2: Node_Uses_const_iterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let use_: *mut Node = begin_2.op_deref();
                if NodeProperties::IsPhi(use_) && Self::IsLive(this, use_) {
                    internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                        &raw mut propagation_roots,
                        &raw const use_,
                    );
                }
                Node_Uses_const_iterator::op_inc(&raw mut begin_2);
            }
        }
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
                PrintF(c"propagation roots: ".as_ptr(), rt::va!());
            }
            for r in rt::values(
                internal_ZoneVector_Node_ptr_45226::begin(&raw mut propagation_roots),
                internal_ZoneVector_Node_ptr_45226::end(&raw mut propagation_roots),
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
        ScheduleEarlyNodeVisitor::Run(&raw mut schedule_early_visitor, &raw mut propagation_roots);
        // Move previously planned nodes.
        // TODO(turbofan): Improve that by supporting bulk moves.
        ZoneVector_ZoneVector_Node_ptr_ptr::resize(
            &raw mut (*this).scheduled_nodes_,
            Schedule::BasicBlockCount((*this).schedule_),
        );
        Self::MovePlannedNodes(this, block, Schedule::block((*this).schedule_, node));
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::large_temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_StdoutStream_Schedule_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_bec36(
                        t_2.live(),
                        c"Schedule after control flow fusion:\n".as_ptr() as *const [i8; 37],
                    ),
                    (*this).schedule_,
                )
            };
        }
    }

    pub unsafe fn MovePlannedNodes(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(
                c"Move planned nodes from id:%d to id:%d\n".as_ptr(),
                rt::va!(BasicBlock::id(from).ToInt(), BasicBlock::id(to).ToInt()),
            );
        }
        let from_nodes = *ZoneVector_ZoneVector_Node_ptr_ptr::op_index(
            &raw mut (*this).scheduled_nodes_,
            BasicBlock::id(from).ToSize(),
        );
        let to_nodes = *ZoneVector_ZoneVector_Node_ptr_ptr::op_index(
            &raw mut (*this).scheduled_nodes_,
            BasicBlock::id(to).ToSize(),
        );
        if from_nodes.is_null() {
            return;
        }
        let range_1: *mut internal_ZoneVector_Node_ptr_45226 = from_nodes;
        for node in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(range_1),
            internal_ZoneVector_Node_ptr_45226::end(range_1),
        ) {
            Schedule::SetBlockForNode((*this).schedule_, to, node);
        }
        if !to_nodes.is_null() {
            internal_ZoneVector_Node_ptr_45226::insert_Node_ptr_ptr_8635(
                to_nodes,
                internal_ZoneVector_Node_ptr_45226::end(to_nodes),
                internal_ZoneVector_Node_ptr_45226::begin(from_nodes),
                internal_ZoneVector_Node_ptr_45226::end(from_nodes),
            );
            internal_ZoneVector_Node_ptr_45226::clear(from_nodes);
        } else {
            swap_ZoneVector_Node_ptr_ptr(
                ZoneVector_ZoneVector_Node_ptr_ptr::op_index(
                    &raw mut (*this).scheduled_nodes_,
                    BasicBlock::id(from).ToSize(),
                ),
                ZoneVector_ZoneVector_Node_ptr_ptr::op_index(
                    &raw mut (*this).scheduled_nodes_,
                    BasicBlock::id(to).ToSize(),
                ),
            );
        }
    }
}

// Computes a schedule from a graph, placing nodes into basic blocks and
// ordering the basic blocks in the special RPO order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler {
    pub zone_: *mut Zone,
    pub graph_: *mut TFGraph,
    pub schedule_: *mut Schedule,
    pub flags_: base_Flags_Flag_u32_5cdde,
    pub scheduled_nodes_: ZoneVector_ZoneVector_Node_ptr_ptr,
    pub schedule_root_nodes_: internal_ZoneVector_Node_ptr_45226,
    pub schedule_queue_: ZoneQueue_Node_ptr,
    pub node_data_: ZoneVector_SchedulerData,
    pub control_flow_builder_: *mut CFGBuilder,
    pub special_rpo_: *mut SpecialRPONumberer,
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
        ZoneQueue_Node_ptr::dtor(&raw mut (*this).schedule_queue_);
    }
}

// Flags that control the mode of operation.
pub type Scheduler_Flag = u32;
impl Scheduler {
    pub const kNoFlags: Scheduler_Flag = 0;
    pub const kSplitNodes: Scheduler_Flag = 1 << 1;
    pub const kTempSchedule: Scheduler_Flag = 1 << 2;

    #[inline]
    pub unsafe fn profile_data(this: *const Self) -> *const ProfileDataFromFile { (*this).profile_data_ }
}

// Placement of a node changes during scheduling. The placement state
// transitions over time while the scheduler is choosing a position:
//
//                   +---------------------+-----+----> kFixed
//                  /                     /     /
//    kUnknown ----+------> kCoupled ----+     /
//                  \                         /
//                   +----> kSchedulable ----+--------> kScheduled
//
// 1) InitializePlacement(): kUnknown -> kCoupled|kSchedulable|kFixed
// 2) UpdatePlacement(): kCoupled|kSchedulable -> kFixed|kScheduled
//
// We maintain the invariant that all nodes that are not reachable
// from the end have kUnknown placement. After the PrepareUses phase runs,
// also the opposite is true - all nodes with kUnknown placement are not
// reachable from the end.
pub type Scheduler_Placement = u32;
impl Scheduler {
    pub const kUnknown: Scheduler_Placement = 0;
    pub const kSchedulable: Scheduler_Placement = 1;
    pub const kFixed: Scheduler_Placement = 2;
    pub const kCoupled: Scheduler_Placement = 3;
    pub const kScheduled: Scheduler_Placement = 4;
}

// Per-node data tracked during scheduling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scheduler_SchedulerData {
    pub minimum_block_: *mut BasicBlock,
    pub unscheduled_count_: i32,
    pub placement_: Scheduler_Placement,
}
