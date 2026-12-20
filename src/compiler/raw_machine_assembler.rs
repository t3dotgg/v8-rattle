// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.cc, src/compiler/raw-machine-assembler.h

use crate::include::v8_internal::kExternalPointerNullTag;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_abaf9;
use crate::lib::__iterator::next::__Cr_next_T_isize_28_ca4eb;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::op_shl_StdoutStream_Schedule_0;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_BasicBlock_ptr_8c753, __Cr_vector_Node_ptr_6063a, vector_LoopHeader};
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_MachineType_Node_ptr};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ce903};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::reloc_info::RelocInfo_Mode;
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    AllocationType, BranchHint, SaveFPRegsMode, branch_hint, kSystemPointerSize, save_fp_regs_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    BranchHintOf, CommonOperatorBuilder, IfValueParametersOf, PhiRepresentationOf, branch_semantics,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{kTaggedBase, memory_access_kind, stack_check_kind};
use crate::src::compiler::heap_refs::{MapRef, OptionalRef};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, MachineOperatorBuilder,
    MachineOperatorBuilder_AlignmentRequirements, MachineOperatorBuilder_Flag, StoreRepresentation, TruncateKind,
    shift_kind,
};
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator};
use crate::src::compiler::node_matchers::IntMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, FieldAccess, ObjectAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::__algorithm::transform::transform_60ec;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::string::String_;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kTrustedPointerNullTag};
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl RawMachineAssembler {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        call_descriptor: *mut CallDescriptor,
        word: MachineRepresentation,
        flags: EnumSet<MachineOperatorBuilder_Flag, usize>,
        alignment_requirements: MachineOperatorBuilder_AlignmentRequirements,
    ) {
        (*this).isolate_ = isolate;
        (*this).graph_ = graph;
        (*this).schedule_ = Zone::New_Schedule(Self::zone(this), Self::zone(this), 0);
        (*this).source_positions_ = Zone::New_SourcePositionTable(Self::zone(this), graph);
        MachineOperatorBuilder::ctor(&raw mut (*this).machine_, Self::zone(this), word, flags, alignment_requirements);
        CommonOperatorBuilder::ctor(&raw mut (*this).common_, Self::zone(this));
        SimplifiedOperatorBuilder::ctor(&raw mut (*this).simplified_, Self::zone(this));
        (*this).call_descriptor_ = call_descriptor;
        (*this).dynamic_js_parameter_count_ = std::ptr::null_mut::<Node>();
        (*this).target_parameter_ = std::ptr::null_mut::<Node>();
        (*this).parameters_ =
            ZoneVector::<*mut Node>::internal_new_usize_Zone_ptr_b8ab7(Self::parameter_count(this), Self::zone(this));
        (*this).current_block_ = Schedule::start(Self::schedule(this));
        let param_count = Self::parameter_count(this) as i32;
        // Add an extra input for the JSFunction parameter to the start node.
        TFGraph::SetStart(
            graph,
            TFGraph::NewNode(
                graph,
                CommonOperatorBuilder::Start(&raw mut (*this).common_, param_count.wrapping_add(1)),
            ),
        );
        if CallDescriptor::IsJSFunctionCall(call_descriptor) {
            (*this).target_parameter_ = Self::AddNode_Operator_ptr_Node_ptr_1166(
                this,
                CommonOperatorBuilder::Parameter(
                    Self::common(this),
                    Linkage::kJSCallClosureParamIndex,
                    std::ptr::null::<i8>(),
                ),
                TFGraph::start(graph),
            );
        }
        let mut i: usize = 0;
        while i < Self::parameter_count(this) {
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).parameters_, i) =
                Self::AddNode_Operator_ptr_Node_ptr_1166(
                    this,
                    CommonOperatorBuilder::Parameter(Self::common(this), i as i32, std::ptr::null::<i8>()),
                    TFGraph::start(graph),
                );
            i += 1;
        }
        TFGraph::SetEnd(graph, TFGraph::NewNode(graph, CommonOperatorBuilder::End(&raw mut (*this).common_, 0)));
        SourcePositionTable::AddDecorator((*this).source_positions_);
    }

    pub unsafe fn SetCurrentExternalSourcePosition(this: *mut Self, file_and_line: pair<*const i8, i32>) {
        let file_id = Isolate::LookupOrAddExternallyCompiledFilename(Self::isolate(this), file_and_line.first);
        let p = SourcePosition::External(file_and_line.second, file_id);
        SourcePositionTable::SetCurrentPosition(Self::source_positions(this), p);
    }

    pub unsafe fn GetCurrentExternalSourcePosition(this: *const Self) -> pair<*const i8, i32> {
        let p = SourcePositionTable::GetCurrentPosition((*this).source_positions_);
        if !p.IsKnown() {
            return pair::<*const i8, i32>::new_mutrtcvoid_i32_0(&mut std::ptr::null_mut::<rt::c_void>(), -1);
        }
        let file_id = p.ExternalFileId();
        let file_name = Isolate::GetExternallyCompiledFilename(Self::isolate(this), file_id);
        let line = p.ExternalLine();
        pair::<*const i8, i32>::__Cr_new_T_T_155_a811d(file_name, line)
    }

    // ===========================================================================
    // The following utility methods create new nodes with specific operators and
    // place them into the current basic block. They don't perform control flow,
    // hence will not switch the current basic block.

    pub unsafe fn NullConstant(this: *mut Self) -> *mut Node {
        Self::HeapConstant(
            this,
            Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn UndefinedConstant(this: *mut Self) -> *mut Node {
        Self::HeapConstant(
            this,
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn RelocatableIntPtrConstant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::RelocatableInt64Constant(this, value, rmode)
        } else {
            Self::RelocatableInt32Constant(this, value as i32, rmode)
        }
    }

    pub unsafe fn OptimizedAllocate(this: *mut Self, size: *mut Node, allocation: AllocationType) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            SimplifiedOperatorBuilder::AllocateRaw(Self::simplified(this), Type::Any(), allocation),
            size,
        )
    }

    /// Only used for tests: Finalizes the schedule and exports it to be used for
    /// code generation. Note that this RawMachineAssembler becomes invalid after
    /// export.
    pub unsafe fn ExportForTest(this: *mut Self) -> *mut Schedule {
        // Compute the correct codegen order.
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- RAW SCHEDULE -------------------------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_Schedule_0(t_1.live(), (*this).schedule_);
            }
        }
        Schedule::EnsureCFGWellFormedness((*this).schedule_);
        Scheduler::ComputeSpecialRPO(Self::zone(this), (*this).schedule_);
        Scheduler::GenerateDominatorTree_Schedule_ptr((*this).schedule_);
        Schedule::PropagateDeferredMark((*this).schedule_);
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- EDGE SPLIT AND PROPAGATED DEFERRED SCHEDULE ------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_StdoutStream_Schedule_0(t_2.live(), (*this).schedule_);
            }
        }
        // Invalidate RawMachineAssembler.
        SourcePositionTable::RemoveDecorator((*this).source_positions_);
        let schedule = (*this).schedule_;
        (*this).schedule_ = std::ptr::null_mut::<Schedule>();
        schedule
    }

    /// Finalizes the schedule and transforms it into a graph that's suitable for
    /// it to be used for Turbofan optimization and re-scheduling. Note that this
    /// RawMachineAssembler becomes invalid after export.
    pub unsafe fn ExportForOptimization(this: *mut Self) -> *mut TFGraph {
        // Compute the correct codegen order.
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- RAW SCHEDULE -------------------------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_Schedule_0(t_1.live(), (*this).schedule_);
            }
        }
        Schedule::EnsureCFGWellFormedness((*this).schedule_);
        Self::OptimizeControlFlow((*this).schedule_, Self::graph(this), Self::common(this));
        Scheduler::ComputeSpecialRPO(Self::zone(this), (*this).schedule_);
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            PrintF(c"--- SCHEDULE BEFORE GRAPH CREATION -------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_StdoutStream_Schedule_0(t_2.live(), (*this).schedule_);
            }
        }
        Self::MakeReschedulable(this);
        // Invalidate RawMachineAssembler.
        (*this).schedule_ = std::ptr::null_mut::<Schedule>();
        Self::graph(this)
    }

    pub unsafe fn OptimizeControlFlow(
        schedule: *mut Schedule,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
    ) {
        let mut changed = true;
        while changed {
            changed = false;
            let mut i: usize = 0;
            while i < ZoneVector::<*mut BasicBlock>::size(Schedule::all_blocks(schedule)) {
                'next: {
                    let block = *ZoneVector::<*mut BasicBlock>::op_index_const(Schedule::all_blocks(schedule), i);
                    if block.is_null() {
                        break 'next;
                    }
                    // Short-circuit a goto if the succeeding block is not a control-flow
                    // merge. This is not really useful on it's own since graph construction
                    // has the same effect, but combining blocks improves the pattern-match on
                    // their structure below.
                    if BasicBlock::control(block) == BasicBlock::kGoto {
                        let successor = BasicBlock::SuccessorAt(block, 0);
                        if BasicBlock::PredecessorCount(successor) == 1 {
                            for node in rt::values(BasicBlock::begin(successor), BasicBlock::end(successor)) {
                                Schedule::SetBlockForNode(schedule, std::ptr::null_mut::<BasicBlock>(), node);
                                Schedule::AddNode(schedule, block, node);
                            }
                            BasicBlock::set_control(block, BasicBlock::control(successor));
                            let control_input = BasicBlock::control_input(successor);
                            BasicBlock::set_control_input(block, control_input);
                            if !control_input.is_null() {
                                Schedule::SetBlockForNode(schedule, block, control_input);
                            }
                            if BasicBlock::deferred(successor) {
                                BasicBlock::set_deferred(block, true);
                            }
                            BasicBlock::ClearSuccessors(block);
                            Schedule::MoveSuccessors(schedule, successor, block);
                            Schedule::ClearBlockById(schedule, BasicBlock::id(successor));
                            changed = true;
                            i = i.wrapping_sub(1);
                            break 'next;
                        }
                    }
                    // Block-cloning in the simple case where a block consists only of a phi
                    // node and a branch on that phi. This just duplicates the branch block
                    // for each predecessor, replacing the phi node with the corresponding phi
                    // input.
                    if BasicBlock::control(block) == BasicBlock::kBranch && BasicBlock::NodeCount(block) == 1 {
                        let phi = BasicBlock::NodeAt(block, 0);
                        if Node::opcode(phi) != IrOpcode::kPhi {
                            break 'next;
                        }
                        let branch = BasicBlock::control_input(block);
                        if NodeProperties::GetValueInput(branch, 0) != phi {
                            break 'next;
                        }
                        if Node::UseCount(phi) != 1 {
                            break 'next;
                        }
                        // Turn projection blocks into normal blocks.
                        let true_block = BasicBlock::SuccessorAt(block, 0);
                        let false_block = BasicBlock::SuccessorAt(block, 1);
                        Node::Kill(*BasicBlock::begin(true_block));
                        BasicBlock::RemoveNode(true_block, BasicBlock::begin(true_block));
                        Node::Kill(*BasicBlock::begin(false_block));
                        BasicBlock::RemoveNode(false_block, BasicBlock::begin(false_block));
                        BasicBlock::ClearPredecessors(true_block);
                        BasicBlock::ClearPredecessors(false_block);
                        let arity = BasicBlock::PredecessorCount(block);
                        for j in 0..arity {
                            let predecessor = BasicBlock::PredecessorAt(block, j);
                            BasicBlock::ClearSuccessors(predecessor);
                            if BasicBlock::deferred(block) {
                                BasicBlock::set_deferred(predecessor, true);
                            }
                            let branch_clone = TFGraph::CloneNode(graph, branch);
                            let phi_input = j as i32;
                            NodeProperties::ReplaceValueInput(
                                branch_clone,
                                NodeProperties::GetValueInput(phi, phi_input),
                                0,
                            );
                            let new_true_block = Schedule::NewBasicBlock(schedule);
                            let new_false_block = Schedule::NewBasicBlock(schedule);
                            BasicBlock::AddNode(
                                new_true_block,
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    graph,
                                    CommonOperatorBuilder::IfTrue(common),
                                    branch_clone,
                                ),
                            );
                            BasicBlock::AddNode(
                                new_false_block,
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    graph,
                                    CommonOperatorBuilder::IfFalse(common),
                                    branch_clone,
                                ),
                            );
                            Schedule::AddGoto(schedule, new_true_block, true_block);
                            Schedule::AddGoto(schedule, new_false_block, false_block);
                            BasicBlock::set_control(predecessor, BasicBlock::kNone);
                            Schedule::AddBranch(schedule, predecessor, branch_clone, new_true_block, new_false_block);
                        }
                        Node::Kill(branch);
                        Schedule::ClearBlockById(schedule, BasicBlock::id(block));
                        changed = true;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// A post-processing pass to add effect and control edges so that the graph
    /// can be optimized and re-scheduled.
    /// TODO(turbofan): Move this to a separate class.
    pub unsafe fn MakeReschedulable(this: *mut Self) {
        rt::local!(block_final_control, __Cr_vector_Node_ptr_6063a);
        __Cr_vector_Node_ptr_6063a::__Cr_ctor_usize_62ffd(
            block_final_control,
            ZoneVector::<*mut BasicBlock>::size(&raw const (*(*this).schedule_).all_blocks_),
        );
        let _block_final_control = rt::guard(block_final_control);
        rt::local!(block_final_effect, __Cr_vector_Node_ptr_6063a);
        __Cr_vector_Node_ptr_6063a::__Cr_ctor_usize_62ffd(
            block_final_effect,
            ZoneVector::<*mut BasicBlock>::size(&raw const (*(*this).schedule_).all_blocks_),
        );
        let _block_final_effect = rt::guard(block_final_effect);
        let mut loop_headers = vector_LoopHeader::new();
        let _loop_headers = rt::guard(&raw mut loop_headers);
        // These are hoisted outside of the loop to avoid re-allocation.
        let mut merge_inputs = __Cr_vector_Node_ptr_6063a::new();
        let _merge_inputs = rt::guard(&raw mut merge_inputs);
        let mut effect_phi_inputs = __Cr_vector_Node_ptr_6063a::new();
        let _effect_phi_inputs = rt::guard(&raw mut effect_phi_inputs);
        let range_1 = Schedule::rpo_order((*this).schedule_);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            let mut current_control = std::ptr::null_mut::<Node>();
            let mut current_effect = std::ptr::null_mut::<Node>();
            if block == Schedule::start((*this).schedule_) {
                current_effect = TFGraph::start(Self::graph(this));
                current_control = current_effect;
            } else if block == Schedule::end((*this).schedule_) {
                let mut i: usize = 0;
                while i < BasicBlock::PredecessorCount(block) {
                    NodeProperties::MergeControlToEnd(
                        Self::graph(this),
                        Self::common(this),
                        BasicBlock::control_input(BasicBlock::PredecessorAt(block, i)),
                    );
                    i += 1;
                }
            } else if BasicBlock::IsLoopHeader(block) {
                // The graph()->start() inputs are just placeholders until we computed the
                // real back-edges and re-structure the control flow so the loop has
                // exactly two predecessors.
                current_control = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    TFGraph::start(Self::graph(this)),
                    TFGraph::start(Self::graph(this)),
                );
                current_effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    TFGraph::start(Self::graph(this)),
                    TFGraph::start(Self::graph(this)),
                    current_control,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    current_effect,
                    current_control,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                vector_LoopHeader::__Cr_push_back_T_6da8b(
                    &raw mut loop_headers,
                    &mut RawMachineAssembler_MakeReschedulable_LoopHeader {
                        block,
                        loop_node: current_control,
                        effect_phi: current_effect,
                    },
                );
            } else if BasicBlock::PredecessorCount(block) == 1 {
                let predecessor = BasicBlock::PredecessorAt(block, 0);
                current_effect =
                    *__Cr_vector_Node_ptr_6063a::op_index(block_final_effect, BasicBlock::id(predecessor).ToSize());
                current_control =
                    *__Cr_vector_Node_ptr_6063a::op_index(block_final_control, BasicBlock::id(predecessor).ToSize());
            } else {
                // Create control merge nodes and effect phis for all predecessor blocks.
                __Cr_vector_Node_ptr_6063a::__Cr_clear_b473f(&raw mut merge_inputs);
                __Cr_vector_Node_ptr_6063a::__Cr_clear_b473f(&raw mut effect_phi_inputs);
                let predecessor_count = BasicBlock::PredecessorCount(block) as i32;
                for i in 0..predecessor_count {
                    let predecessor = BasicBlock::PredecessorAt(block, i as usize);
                    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
                        &raw mut merge_inputs,
                        *__Cr_vector_Node_ptr_6063a::op_index(
                            block_final_control,
                            BasicBlock::id(predecessor).ToSize(),
                        ),
                    );
                    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
                        &raw mut effect_phi_inputs,
                        *__Cr_vector_Node_ptr_6063a::op_index(block_final_effect, BasicBlock::id(predecessor).ToSize()),
                    );
                }
                current_control = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), predecessor_count),
                    __Cr_vector_Node_ptr_6063a::size(&raw const merge_inputs) as i32,
                    __Cr_vector_Node_ptr_6063a::data(&raw mut merge_inputs),
                    false,
                );
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut effect_phi_inputs, current_control);
                current_effect = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), predecessor_count),
                    __Cr_vector_Node_ptr_6063a::size(&raw const effect_phi_inputs) as i32,
                    __Cr_vector_Node_ptr_6063a::data(&raw mut effect_phi_inputs),
                    false,
                );
            }
            let update_current_control_and_effect = RawMachineAssembler_MakeReschedulable_Lambda {
                current_effect: &raw mut current_effect,
                this_: this,
                current_control: &raw mut current_control,
            };
            for node in rt::values(BasicBlock::begin(block), BasicBlock::end(block)) {
                RawMachineAssembler_MakeReschedulable_Lambda::call(&raw const update_current_control_and_effect, node);
            }
            if BasicBlock::deferred(block) {
                Self::MarkControlDeferred(this, current_control);
            }
            let block_terminator = BasicBlock::control_input(block);
            if !block_terminator.is_null() {
                RawMachineAssembler_MakeReschedulable_Lambda::call(
                    &raw const update_current_control_and_effect,
                    block_terminator,
                );
            }
            *__Cr_vector_Node_ptr_6063a::op_index(block_final_effect, BasicBlock::id(block).ToSize()) = current_effect;
            *__Cr_vector_Node_ptr_6063a::op_index(block_final_control, BasicBlock::id(block).ToSize()) =
                current_control;
        }
        // Fix-up loop backedges and re-structure control flow so that loop nodes have
        // exactly two control predecessors.
        for loop_header in rt::each(
            vector_LoopHeader::begin(&raw mut loop_headers).__i_,
            vector_LoopHeader::end(&raw mut loop_headers).__i_,
        ) {
            let block = (*loop_header).block;
            let mut loop_entries = __Cr_vector_BasicBlock_ptr_8c753::new();
            let _loop_entries = rt::guard(&raw mut loop_entries);
            let mut loop_backedges = __Cr_vector_BasicBlock_ptr_8c753::new();
            let _loop_backedges = rt::guard(&raw mut loop_backedges);
            let mut i: usize = 0;
            while i < BasicBlock::PredecessorCount(block) {
                let predecessor = BasicBlock::PredecessorAt(block, i);
                if BasicBlock::LoopContains(block, predecessor) {
                    __Cr_vector_BasicBlock_ptr_8c753::__Cr_push_back_T_7444b(&raw mut loop_backedges, predecessor);
                } else {
                    __Cr_vector_BasicBlock_ptr_8c753::__Cr_push_back_T_7444b(&raw mut loop_entries, predecessor);
                }
                i += 1;
            }
            let entrance_count = __Cr_vector_BasicBlock_ptr_8c753::size(&raw const loop_entries) as i32;
            let backedge_count = __Cr_vector_BasicBlock_ptr_8c753::size(&raw const loop_backedges) as i32;
            let control_loop_entry = Self::CreateNodeFromPredecessors(
                this,
                &raw const loop_entries,
                block_final_control,
                CommonOperatorBuilder::Merge(Self::common(this), entrance_count),
                &rt::scoped(__Cr_vector_Node_ptr_6063a::new()).0,
            );
            let control_backedge = Self::CreateNodeFromPredecessors(
                this,
                &raw const loop_backedges,
                block_final_control,
                CommonOperatorBuilder::Merge(Self::common(this), backedge_count),
                &rt::scoped(__Cr_vector_Node_ptr_6063a::new()).0,
            );
            let effect_loop_entry: *mut Node = {
                let mut t_2 = rt::room!([*mut Node; 1]);
                rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
                Self::CreateNodeFromPredecessors(
                    this,
                    &raw const loop_entries,
                    block_final_effect,
                    CommonOperatorBuilder::EffectPhi(Self::common(this), entrance_count),
                    {
                        __Cr_vector_Node_ptr_6063a::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Node> {
                                __begin_: {
                                    t_2 = [control_loop_entry];
                                    &raw const t_2
                                } as *const *mut Node,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                )
            };
            let effect_backedge: *mut Node = {
                let mut t_4 = rt::room!([*mut Node; 1]);
                rt::temp!(t_3, __Cr_vector_Node_ptr_6063a);
                Self::CreateNodeFromPredecessors(
                    this,
                    &raw const loop_backedges,
                    block_final_effect,
                    CommonOperatorBuilder::EffectPhi(Self::common(this), backedge_count),
                    {
                        __Cr_vector_Node_ptr_6063a::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Node> {
                                __begin_: {
                                    t_4 = [control_backedge];
                                    &raw const t_4
                                } as *const *mut Node,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                )
            };
            Node::ReplaceInput((*loop_header).loop_node, 0, control_loop_entry);
            Node::ReplaceInput((*loop_header).loop_node, 1, control_backedge);
            Node::ReplaceInput((*loop_header).effect_phi, 0, effect_loop_entry);
            Node::ReplaceInput((*loop_header).effect_phi, 1, effect_backedge);
            for node in rt::values(BasicBlock::begin(block), BasicBlock::end(block)) {
                if Node::opcode(node) == IrOpcode::kPhi {
                    Self::MakePhiBinary(
                        this,
                        node,
                        __Cr_vector_BasicBlock_ptr_8c753::size(&raw const loop_entries) as i32,
                        control_loop_entry,
                        control_backedge,
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssembler_MakeReschedulable_LoopHeader {
    pub block: *mut BasicBlock,
    pub loop_node: *mut Node,
    pub effect_phi: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssembler_MakeReschedulable_Lambda {
    pub current_effect: *mut *mut Node,
    pub this_: *mut RawMachineAssembler,
    pub current_control: *mut *mut Node,
}

impl RawMachineAssembler_MakeReschedulable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        let existing_effect_and_control =
            IrOpcode::IsIfProjectionOpcode(Node::opcode(node)) || IrOpcode::IsPhiOpcode(Node::opcode(node));
        if Operator::EffectInputCount(Node::op(node)) > 0 {
            if existing_effect_and_control {
                NodeProperties::ReplaceEffectInput(node, *(*this).current_effect, 0);
            } else {
                Node::AppendInput(
                    node,
                    TFGraph::zone(RawMachineAssembler::graph((*this).this_)),
                    *(*this).current_effect,
                );
            }
        }
        if Operator::ControlInputCount(Node::op(node)) > 0 {
            if existing_effect_and_control {
                NodeProperties::ReplaceControlInput(node, *(*this).current_control, 0);
            } else {
                Node::AppendInput(
                    node,
                    TFGraph::zone(RawMachineAssembler::graph((*this).this_)),
                    *(*this).current_control,
                );
            }
        }
        if Operator::EffectOutputCount(Node::op(node)) > 0 {
            *(*this).current_effect = node;
        }
        if Operator::ControlOutputCount(Node::op(node)) > 0 {
            *(*this).current_control = node;
        }
    }
}

impl RawMachineAssembler {
    pub unsafe fn CreateNodeFromPredecessors(
        this: *mut Self,
        predecessors: *const __Cr_vector_BasicBlock_ptr_8c753,
        sidetable: *const __Cr_vector_Node_ptr_6063a,
        op: *const Operator,
        additional_inputs: *const __Cr_vector_Node_ptr_6063a,
    ) -> *mut Node {
        if __Cr_vector_BasicBlock_ptr_8c753::size(predecessors) == 1 {
            return *__Cr_vector_Node_ptr_6063a::op_index_const(
                sidetable,
                BasicBlock::id(*__Cr_vector_BasicBlock_ptr_8c753::front_const(predecessors)).ToSize(),
            );
        }
        let mut inputs = __Cr_vector_Node_ptr_6063a::new();
        let _inputs = rt::guard(&raw mut inputs);
        __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(
            &raw mut inputs,
            __Cr_vector_BasicBlock_ptr_8c753::size(predecessors),
        );
        for predecessor in rt::values(
            __Cr_vector_BasicBlock_ptr_8c753::begin_const(predecessors).__i_,
            __Cr_vector_BasicBlock_ptr_8c753::end_const(predecessors).__i_,
        ) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
                &raw mut inputs,
                *__Cr_vector_Node_ptr_6063a::op_index_const(sidetable, BasicBlock::id(predecessor).ToSize()),
            );
        }
        for additional_input in rt::values(
            __Cr_vector_Node_ptr_6063a::begin_const(additional_inputs).__i_,
            __Cr_vector_Node_ptr_6063a::end_const(additional_inputs).__i_,
        ) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, additional_input);
        }
        TFGraph::NewNode_i32(
            Self::graph(this),
            op,
            __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
            __Cr_vector_Node_ptr_6063a::data(&raw mut inputs),
            false,
        )
    }

    pub unsafe fn MakePhiBinary(
        this: *mut Self,
        phi: *mut Node,
        split_point: i32,
        left_control: *mut Node,
        right_control: *mut Node,
    ) {
        let value_count = Operator::ValueInputCount(Node::op(phi));
        if value_count == 2 {
            return;
        }
        let rep = PhiRepresentationOf(Node::op(phi));
        let left_input_count = split_point;
        let right_input_count = value_count.wrapping_sub(split_point);
        let left_input: *mut Node = if left_input_count == 1 {
            NodeProperties::GetValueInput(phi, 0)
        } else {
            let mut inputs = __Cr_vector_Node_ptr_6063a::new();
            let _inputs = rt::guard(&raw mut inputs);
            __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(&raw mut inputs, left_input_count as usize);
            for i in 0..left_input_count {
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                    &raw mut inputs,
                    NodeProperties::GetValueInput(phi, i),
                );
            }
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, left_control);
            TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), rep, left_input_count),
                __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
                __Cr_vector_Node_ptr_6063a::data(&raw mut inputs),
                false,
            )
        };
        let right_input: *mut Node = if right_input_count == 1 {
            NodeProperties::GetValueInput(phi, split_point)
        } else {
            let mut inputs = __Cr_vector_Node_ptr_6063a::new();
            let _inputs_2 = rt::guard(&raw mut inputs);
            for i in split_point..value_count {
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                    &raw mut inputs,
                    NodeProperties::GetValueInput(phi, i),
                );
            }
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut inputs, right_control);
            TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), rep, right_input_count),
                __Cr_vector_Node_ptr_6063a::size(&raw const inputs) as i32,
                __Cr_vector_Node_ptr_6063a::data(&raw mut inputs),
                false,
            )
        };
        let control = NodeProperties::GetControlInput(phi, 0);
        Node::TrimInputCount(phi, 3);
        Node::ReplaceInput(phi, 0, left_input);
        Node::ReplaceInput(phi, 1, right_input);
        Node::ReplaceInput(phi, 2, control);
        NodeProperties::ChangeOp(phi, CommonOperatorBuilder::Phi(Self::common(this), rep, 2));
    }

    pub unsafe fn MarkControlDeferred(this: *mut Self, mut control_node: *mut Node) {
        let mut new_branch_hint: BranchHint = 0;
        let mut responsible_branch: *mut Node = std::ptr::null_mut::<Node>();
        while responsible_branch.is_null() {
            match Node::opcode(control_node) {
                IrOpcode::kIfException => {
                    // IfException projections are deferred by default.
                    return;
                }
                IrOpcode::kIfSuccess => {
                    control_node = NodeProperties::GetControlInput(control_node, 0);
                }
                IrOpcode::kIfValue => {
                    let parameters = *IfValueParametersOf(Node::op(control_node));
                    if parameters.hint() != branch_hint::kFalse {
                        NodeProperties::ChangeOp(
                            control_node,
                            CommonOperatorBuilder::IfValue(
                                Self::common(this),
                                parameters.value(),
                                parameters.comparison_order(),
                                branch_hint::kFalse,
                            ),
                        );
                    }
                    return;
                }
                IrOpcode::kIfDefault => {
                    if BranchHintOf(Node::op(control_node)) != branch_hint::kFalse {
                        NodeProperties::ChangeOp(
                            control_node,
                            CommonOperatorBuilder::IfDefault(Self::common(this), branch_hint::kFalse),
                        );
                    }
                    return;
                }
                IrOpcode::kIfTrue => {
                    let branch = NodeProperties::GetControlInput(control_node, 0);
                    let hint = BranchHintOf(Node::op(branch));
                    if hint == branch_hint::kTrue {
                        // The other possibility is also deferred, so the responsible branch
                        // has to be before.
                        control_node = NodeProperties::GetControlInput(branch, 0);
                        continue;
                    }
                    new_branch_hint = branch_hint::kFalse;
                    responsible_branch = branch;
                }
                IrOpcode::kIfFalse => {
                    let branch = NodeProperties::GetControlInput(control_node, 0);
                    let hint = BranchHintOf(Node::op(branch));
                    if hint == branch_hint::kFalse {
                        // The other possibility is also deferred, so the responsible branch
                        // has to be before.
                        control_node = NodeProperties::GetControlInput(branch, 0);
                        continue;
                    }
                    new_branch_hint = branch_hint::kTrue;
                    responsible_branch = branch;
                }
                IrOpcode::kMerge => {
                    let mut i: i32 = 0;
                    while i < Operator::ControlInputCount(Node::op(control_node)) {
                        Self::MarkControlDeferred(this, NodeProperties::GetControlInput(control_node, i));
                        i += 1;
                    }
                    return;
                }
                IrOpcode::kLoop => {
                    control_node = NodeProperties::GetControlInput(control_node, 0);
                }
                IrOpcode::kBranch | IrOpcode::kSwitch => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                IrOpcode::kStart => return,
                _ => {
                    control_node = NodeProperties::GetControlInput(control_node, 0);
                }
            }
        }
        let hint = BranchHintOf(Node::op(responsible_branch));
        if hint == new_branch_hint {
            return;
        }
        NodeProperties::ChangeOp(
            responsible_branch,
            CommonOperatorBuilder::Branch(Self::common(this), new_branch_hint, branch_semantics::kUnspecified),
        );
    }

    /// Parameters.
    pub unsafe fn TargetParameter(this: *mut Self) -> *mut Node { (*this).target_parameter_ }

    pub unsafe fn Parameter(this: *mut Self, index: usize) -> *mut Node {
        *ZoneVector::<*mut Node>::op_index(&raw mut (*this).parameters_, index)
    }

    // ===========================================================================
    // The following utility methods deal with control flow, hence might switch
    // the current basic block or create new basic blocks for labels.

    /// Control flow.
    pub unsafe fn Goto(this: *mut Self, label: *mut RawMachineLabel) {
        Schedule::AddGoto(Self::schedule(this), Self::CurrentBlock(this), Self::Use(this, label));
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Branch(
        this: *mut Self,
        condition: *mut Node,
        true_val: *mut RawMachineLabel,
        false_val: *mut RawMachineLabel,
        branch_hint: BranchHint,
    ) {
        let branch = Self::MakeNode(
            this,
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint, branch_semantics::kUnspecified),
            1,
            &raw const condition,
        );
        let true_block = Schedule::NewBasicBlock(Self::schedule(this));
        let false_block = Schedule::NewBasicBlock(Self::schedule(this));
        Schedule::AddBranch(Self::schedule(this), Self::CurrentBlock(this), branch, true_block, false_block);
        BasicBlock::AddNode(
            true_block,
            Self::MakeNode(this, CommonOperatorBuilder::IfTrue(Self::common(this)), 1, &raw const branch),
        );
        Schedule::AddGoto(Self::schedule(this), true_block, Self::Use(this, true_val));
        BasicBlock::AddNode(
            false_block,
            Self::MakeNode(this, CommonOperatorBuilder::IfFalse(Self::common(this)), 1, &raw const branch),
        );
        Schedule::AddGoto(Self::schedule(this), false_block, Self::Use(this, false_val));
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    /// Add success / exception successor blocks and ends the current block ending
    /// in a potentially throwing call node.
    pub unsafe fn Continuations(
        this: *mut Self,
        call: *mut Node,
        if_success: *mut RawMachineLabel,
        if_exception: *mut RawMachineLabel,
    ) {
        Schedule::AddCall(
            Self::schedule(this),
            Self::CurrentBlock(this),
            call,
            Self::Use(this, if_success),
            Self::Use(this, if_exception),
        );
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Switch(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut RawMachineLabel,
        case_values: *const i32,
        case_labels: *mut *mut RawMachineLabel,
        case_count: usize,
    ) {
        let succ_count = case_count.wrapping_add(1);
        let switch_node =
            Self::MakeNode(this, CommonOperatorBuilder::Switch(Self::common(this), succ_count), 1, &raw const index);
        let succ_blocks = Zone::internal_AllocateArray_usize_115_76b27::<*mut BasicBlock>(Self::zone(this), succ_count);
        for i in 0..case_count {
            let case_value = *case_values.add(i);
            let case_block = Schedule::NewBasicBlock(Self::schedule(this));
            let case_node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfValue(Self::common(this), case_value, 0, branch_hint::kNone),
                switch_node,
            );
            Schedule::AddNode(Self::schedule(this), case_block, case_node);
            Schedule::AddGoto(Self::schedule(this), case_block, Self::Use(this, *case_labels.add(i)));
            *succ_blocks.add(i) = case_block;
        }
        let default_block = Schedule::NewBasicBlock(Self::schedule(this));
        let default_node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfDefault(Self::common(this), branch_hint::kNone),
            switch_node,
        );
        Schedule::AddNode(Self::schedule(this), default_block, default_node);
        Schedule::AddGoto(Self::schedule(this), default_block, Self::Use(this, default_label));
        *succ_blocks.add(case_count) = default_block;
        Schedule::AddSwitch(Self::schedule(this), Self::CurrentBlock(this), switch_node, succ_blocks, succ_count);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Return(this: *mut Self, value: *mut Node) {
        let mut values: [*mut Node; 2] = [Self::Int32Constant(this, 0), value];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 1),
            2,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Return_Node_ptr_Node_ptr(this: *mut Self, v1: *mut Node, v2: *mut Node) {
        let mut values: [*mut Node; 3] = [Self::Int32Constant(this, 0), v1, v2];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 2),
            3,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Return_Node_ptr_Node_ptr_Node_ptr(this: *mut Self, v1: *mut Node, v2: *mut Node, v3: *mut Node) {
        let mut values: [*mut Node; 4] = [Self::Int32Constant(this, 0), v1, v2, v3];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 3),
            4,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Return_Node_ptr_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
        v4: *mut Node,
    ) {
        let mut values: [*mut Node; 5] = [Self::Int32Constant(this, 0), v1, v2, v3, v4];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 4),
            5,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Return_i32(this: *mut Self, count: i32, vs: *mut *mut Node) {
        let values = rt::operator_new(rt::array_size::<*mut Node>(count.wrapping_add(1) as usize, 0)) as *mut *mut Node;
        *values.add(0) = Self::Int32Constant(this, 0);
        for i in 0..count {
            *values.offset((i + 1) as isize) = *vs.offset(i as isize);
        }
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), count),
            count.wrapping_add(1),
            values,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
        if !values.is_null() {
            rt::operator_delete(values as *mut rt::c_void);
        }
    }

    pub unsafe fn PopAndReturn(this: *mut Self, pop: *mut Node, value: *mut Node) {
        // PopAndReturn is supposed to be used ONLY in CSA/Torque builtins for
        // dropping ALL JS arguments that are currently located on the stack.
        // The check below ensures that there are no directly accessible stack
        // parameters from current builtin, which implies that the builtin with
        // JS calling convention (TFJ) was created with kDontAdaptArgumentsSentinel.
        // This simplifies semantics of this instruction because in case of presence
        // of directly accessible stack parameters it's impossible to distinguish
        // the following cases:
        // 1) stack parameter is included in JS arguments (and therefore it will be
        //    dropped as a part of 'pop' number of arguments),
        // 2) stack parameter is NOT included in JS arguments (and therefore it should
        //    be dropped in ADDITION to the 'pop' number of arguments).
        // Additionally, in order to simplify assembly code, PopAndReturn is also
        // not allowed in builtins with stub linkage and parameters on stack.
        let _cmp = CmpEQImpl_usize_i32(CallDescriptor::ParameterSlotCount(Self::call_descriptor(this)), 0);
        rt::check!(_cmp, V8_Fatal, c"call_descriptor()->ParameterSlotCount() == 0");
        let mut values: [*mut Node; 2] = [pop, value];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 1),
            2,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn PopAndReturn_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        pop: *mut Node,
        v1: *mut Node,
        v2: *mut Node,
    ) {
        let mut values: [*mut Node; 3] = [pop, v1, v2];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 2),
            3,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn PopAndReturn_Node_ptr_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        pop: *mut Node,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
    ) {
        let mut values: [*mut Node; 4] = [pop, v1, v2, v3];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 3),
            4,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn PopAndReturn_Node_ptr_Node_ptr_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        pop: *mut Node,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
        v4: *mut Node,
    ) {
        let mut values: [*mut Node; 5] = [pop, v1, v2, v3, v4];
        let ret_ = Self::MakeNode(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 4),
            5,
            &raw mut values as *const *mut Node,
        );
        Schedule::AddReturn(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn AbortCSADcheck(this: *mut Self, message: *mut Node) {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::AbortCSADcheck(Self::machine(this)),
            message,
        );
    }

    pub unsafe fn DebugBreak(this: *mut Self) {
        Self::AddNode(this, MachineOperatorBuilder::DebugBreak(Self::machine(this)));
    }

    pub unsafe fn Unreachable(this: *mut Self) {
        let ret_ =
            Self::MakeNode(this, CommonOperatorBuilder::Throw(Self::common(this)), 0, std::ptr::null::<*mut Node>());
        Schedule::AddThrow(Self::schedule(this), Self::CurrentBlock(this), ret_);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn Comment(this: *mut Self, msg: *const basic_string<i8>) {
        let length = <basic_string<i8>>::__Cr_length_const_f9999(msg).wrapping_add(1);
        let zone_buffer = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), length);
        MemCopy(
            zone_buffer as *mut rt::c_void,
            <basic_string<i8>>::__Cr_c_str_const_e0295(msg) as *const rt::c_void,
            length,
        );
        Self::AddNode(this, MachineOperatorBuilder::Comment(Self::machine(this), zone_buffer));
    }

    pub unsafe fn StaticAssert(this: *mut Self, value: *mut Node, source: *const i8) {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            CommonOperatorBuilder::StaticAssert(Self::common(this), source),
            value,
        );
    }

    /// Call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn CallN(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // +1 is for target.
        Self::AddNode_i32(this, CommonOperatorBuilder::Call(Self::common(this), call_descriptor), input_count, inputs)
    }

    /// Call a given call descriptor and the given arguments and frame-state.
    /// The call target and frame state are passed as part of the {inputs} array.
    pub unsafe fn CallNWithFrameState(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // +2 is for target and frame state.
        Self::AddNode_i32(this, CommonOperatorBuilder::Call(Self::common(this), call_descriptor), input_count, inputs)
    }

    /// Tail call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn TailCallN(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) {
        // +1 is for target.
        let tail_call = Self::MakeNode(
            this,
            CommonOperatorBuilder::TailCall(Self::common(this), call_descriptor),
            input_count,
            inputs,
        );
        Schedule::AddTailCall(Self::schedule(this), Self::CurrentBlock(this), tail_call);
        (*this).current_block_ = std::ptr::null_mut::<BasicBlock>();
    }
}

pub type FunctionDescriptorMode = u32;
pub const kHasFunctionDescriptor: FunctionDescriptorMode = 0;
pub const kNoFunctionDescriptor: FunctionDescriptorMode = 1;

pub unsafe fn CallCFunctionImpl(
    rasm: *mut RawMachineAssembler,
    function: *mut Node,
    mut return_type: __Cr_optional_15d95<MachineType>,
    args: initializer_list_pair_MachineType_Node_ptr,
    caller_saved_regs: bool,
    mode: SaveFPRegsMode,
    no_function_descriptor: FunctionDescriptorMode,
) -> *mut Node {
    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
        RawMachineAssembler::zone(rasm),
        if return_type.__Cr_to_bool_const_b2e93() { 1i32 } else { 0i32 } as usize,
        args.size(),
    );
    if return_type.__Cr_to_bool_const_b2e93() {
        SignatureBuilder_MachineSignature_MachineType::AddReturn(
            &raw mut builder,
            *__Cr_optional_15d95::<MachineType>::__Cr_op_deref_67575(&raw mut return_type),
        );
    }
    for arg in rt::each(args.begin(), args.end()) {
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, (*arg).first);
    }
    let caller_saved_fp_regs = caller_saved_regs && mode == save_fp_regs_mode::kSave;
    let mut flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags);
    if caller_saved_regs {
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kCallerSavedRegisters);
    }
    if caller_saved_fp_regs {
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kCallerSavedFPRegisters);
    }
    if no_function_descriptor != 0 {
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kNoFunctionDescriptor);
    }
    let call_descriptor = Linkage::GetSimplifiedCDescriptor(
        RawMachineAssembler::zone(rasm),
        SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
        flags,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoThrow),
    );
    rt::local!(nodes, base_SmallVector_fb147<*mut Node, 10>);
    <base_SmallVector_fb147<*mut Node, 10>>::ctor_usize_T::<{ base_kInlineSize_ce903 }>(
        nodes,
        args.size().wrapping_add(1),
        rt::zeroed!(allocator<*mut Node>),
    );
    let _nodes = rt::guard(nodes);
    *<base_SmallVector_fb147<*mut Node, 10>>::op_index(nodes, 0) = function;
    transform_60ec(
        args.begin(),
        args.end(),
        __Cr_next_T_isize_28_ca4eb::<*mut Node>(<base_SmallVector_fb147<*mut Node, 10>>::begin(nodes), 1),
        CallCFunctionImpl_Lambda { _empty: 0 },
    );
    let common = RawMachineAssembler::common(rasm);
    RawMachineAssembler::AddNode_i32(
        rasm,
        CommonOperatorBuilder::Call(common, call_descriptor),
        <base_SmallVector_fb147<*mut Node, 10>>::size(nodes) as i32,
        <base_SmallVector_fb147<*mut Node, 10>>::begin(nodes),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallCFunctionImpl_Lambda {
    pub _empty: u8,
}

impl CallCFunctionImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: pair<MachineType, *mut Node>) -> *mut Node { arg.second }
}

impl RawMachineAssembler {
    pub unsafe fn CallCFunction_initializer_list_pair_MachineType_Node_ptr(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        CallCFunctionImpl(this, function, return_type, args, false, save_fp_regs_mode::kIgnore, kHasFunctionDescriptor)
    }

    pub unsafe fn CallCFunctionWithoutFunctionDescriptor(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        CallCFunctionImpl(
            this,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(return_type),
            args,
            false,
            save_fp_regs_mode::kIgnore,
            kNoFunctionDescriptor,
        )
    }

    pub unsafe fn CallCFunctionWithCallerSavedRegisters(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        CallCFunctionImpl(
            this,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(return_type),
            args,
            true,
            mode,
            kHasFunctionDescriptor,
        )
    }

    pub unsafe fn Use(this: *mut Self, label: *mut RawMachineLabel) -> *mut BasicBlock {
        (*label).used_ = true;
        Self::EnsureBlock(this, label)
    }

    pub unsafe fn EnsureBlock(this: *mut Self, label: *mut RawMachineLabel) -> *mut BasicBlock {
        if (*label).block_.is_null() {
            (*label).block_ = Schedule::NewBasicBlock(Self::schedule(this));
        }
        (*label).block_
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut RawMachineLabel) {
        (*label).bound_ = true;
        (*this).current_block_ = Self::EnsureBlock(this, label);
        BasicBlock::set_deferred((*this).current_block_, (*label).deferred_);
    }

    pub unsafe fn InsideBlock(this: *mut Self) -> bool { !(*this).current_block_.is_null() }

    pub unsafe fn IsAtStart(this: *const Self) -> bool {
        if (*this).current_block_ != Schedule::start((*this).schedule_) {
            return false;
        }
        for node in rt::values(BasicBlock::begin((*this).current_block_), BasicBlock::end((*this).current_block_)) {
            if Node::opcode(node) == IrOpcode::kCall
                || Node::opcode(node) == IrOpcode::kAllocate
                || Node::opcode(node) == IrOpcode::kAllocateRaw
            {
                return false;
            }
        }
        true
    }

    pub unsafe fn CurrentBlock(this: *mut Self) -> *mut BasicBlock { (*this).current_block_ }

    pub unsafe fn Phi(
        this: *mut Self,
        rep: MachineRepresentation,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            Self::zone(this),
            input_count.wrapping_add(1) as usize,
        );
        __Cr_copy_T_T_T_128_abaf9::<*mut Node>(inputs, inputs.offset(input_count as isize), buffer);
        *buffer.offset(input_count as isize) = TFGraph::start(Self::graph(this));
        Self::AddNode_i32(
            this,
            CommonOperatorBuilder::Phi(Self::common(this), rep, input_count),
            input_count.wrapping_add(1),
            buffer,
        )
    }

    pub unsafe fn AppendPhiInput(this: *mut Self, phi: *mut Node, new_input: *mut Node) {
        let op = Node::op(phi);
        let new_op = CommonOperatorBuilder::ResizeMergeOrPhi(Self::common(this), op, Node::InputCount(phi));
        Node::InsertInput(phi, Self::zone(this), Node::InputCount(phi).wrapping_sub(1), new_input);
        NodeProperties::ChangeOp(phi, new_op);
    }

    // ===========================================================================
    // The following generic node creation methods can be used for operators that
    // are not covered by the above utility methods. There should rarely be a need
    // to do that outside of testing though.

    pub unsafe fn AddNode_i32(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let node = Self::MakeNode(this, op, input_count, inputs);
        Schedule::AddNode(Self::schedule(this), Self::CurrentBlock(this), node);
        node
    }

    pub unsafe fn MakeNode(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // The raw machine assembler nodes do not have effect and control inputs,
        // so we disable checking input counts here.
        TFGraph::NewNodeUnchecked(Self::graph(this), op, input_count, inputs, false)
    }
}

impl RawMachineLabel {
    pub unsafe fn dtor(this: *mut Self) {}
}

/// The RawMachineAssembler produces a low-level IR graph. All nodes are wired
/// into a graph and also placed into a schedule immediately, hence subsequent
/// code generation can happen without the need for scheduling.
///
/// In order to create a schedule on-the-fly, the assembler keeps track of basic
/// blocks by having one current basic block being populated and by referencing
/// other basic blocks through the use of labels.
///
/// Also note that the generated graph is only valid together with the generated
/// schedule, using one without the other is invalid as the graph is inherently
/// non-schedulable due to missing control and effect dependencies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssembler {
    pub isolate_: *mut Isolate,
    pub graph_: *mut TFGraph,
    pub schedule_: *mut Schedule,
    pub source_positions_: *mut SourcePositionTable,
    pub machine_: MachineOperatorBuilder,
    pub common_: CommonOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub call_descriptor_: *mut CallDescriptor,
    /// See the dynamic_js_parameter_count() getter for an explanation of this
    /// field. If we're generating the code for a builtin that needs to obtain the
    /// parameter count at runtime, then this field will contain a node storing
    /// the actual parameter count. Otherwise it will be nullptr.
    pub dynamic_js_parameter_count_: *mut Node,
    pub target_parameter_: *mut Node,
    pub parameters_: ZoneVector<*mut Node>,
    pub current_block_: *mut BasicBlock,
}

impl RawMachineAssembler {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine_ }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common_ }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }

    #[inline]
    pub unsafe fn call_descriptor(this: *const Self) -> *mut CallDescriptor { (*this).call_descriptor_ }

    /// Constants.
    #[inline]
    pub unsafe fn PointerConstant(this: *mut Self, value: *mut rt::c_void) -> *mut Node {
        Self::IntPtrConstant(this, value as usize as isize)
    }

    #[inline]
    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        // TODO(dcarney): mark generated code as unserializable if value != 0.
        if kSystemPointerSize == 8 { Self::Int64Constant(this, value) } else { Self::Int32Constant(this, value as i32) }
    }

    #[inline]
    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::Int32Constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn StackSlot_MachineRepresentation(
        this: *mut Self,
        rep: MachineRepresentation,
        alignment: i32,
    ) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::StackSlot(Self::machine(this), rep, alignment))
    }

    #[inline]
    pub unsafe fn StackSlot(this: *mut Self, size: i32, alignment: i32) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::StackSlot_i32(Self::machine(this), size, alignment, false))
    }

    #[inline]
    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::Int64Constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::NumberConstant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::Float32Constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::Float64Constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn HeapConstant(this: *mut Self, object: Handle<HeapObject>) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::HeapConstant(Self::common(this), &raw const object))
    }

    #[inline]
    pub unsafe fn ExternalConstant(this: *mut Self, address: ExternalReference) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::ExternalConstant(Self::common(this), &raw const address))
    }

    #[inline]
    pub unsafe fn RelocatableInt32Constant(this: *mut Self, value: i32, rmode: RelocInfo_Mode) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::RelocatableInt32Constant(Self::common(this), value, rmode))
    }

    #[inline]
    pub unsafe fn RelocatableInt64Constant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *mut Node {
        Self::AddNode(this, CommonOperatorBuilder::RelocatableInt64Constant(Self::common(this), value, rmode))
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, index: i32, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            CommonOperatorBuilder::Projection(Self::common(this), index as usize),
            a,
        )
    }

    /// Memory Operations.
    #[inline]
    pub unsafe fn Load(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        Self::Load_Node_ptr(this, type_, base, Self::IntPtrConstant(this, 0))
    }

    #[inline]
    pub unsafe fn Load_Node_ptr(this: *mut Self, type_: MachineType, base: *mut Node, index: *mut Node) -> *mut Node {
        let op = MachineOperatorBuilder::Load(Self::machine(this), type_);
        let load = Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(this, op, base, index);
        load
    }

    #[inline]
    pub unsafe fn LoadImmutable(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        Self::LoadImmutable_Node_ptr(this, type_, base, Self::IntPtrConstant(this, 0))
    }

    #[inline]
    pub unsafe fn LoadImmutable_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        let op = MachineOperatorBuilder::LoadImmutable(Self::machine(this), type_);
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(this, op, base, index)
    }

    #[inline]
    pub unsafe fn IsMapOffsetConstant(this: *mut Self, node: *mut Node) -> bool {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node);
        if IntMatcher::<isize, 28>::Is_isize_ref(&raw const m, &(offset_of!(HeapObject, map_) as isize)) {
            return true;
        }
        // Test if `node` is a `Phi(Int64Constant(0))`
        if Node::opcode(node) == IrOpcode::kPhi {
            let range_1 = Node::inputs(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let input = begin_1.op_deref();
                if !IntMatcher::<isize, 28>::Is_isize_ref(
                    &IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(input),
                    &(offset_of!(HeapObject, map_) as isize),
                ) {
                    return false;
                }
                Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn LoadFromObject(this: *mut Self, type_: MachineType, base: *mut Node, offset: *mut Node) -> *mut Node {
        let access = ObjectAccess::new(type_, kNoWriteBarrier);
        let load = Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            SimplifiedOperatorBuilder::LoadFromObject(Self::simplified(this), &raw const access),
            base,
            offset,
        );
        load
    }

    #[inline]
    pub unsafe fn LoadProtectedPointerFromObject(this: *mut Self, base: *mut Node, offset: *mut Node) -> *mut Node {
        let tagged = Self::LoadFromObject(this, MachineType::Int32(), base, offset);
        let trusted_cage_base = Self::LoadImmutable_Node_ptr(
            this,
            MachineType::Pointer(),
            Self::LoadRootRegister(this),
            Self::IntPtrConstant(this, IsolateData::trusted_cage_base_offset() as isize),
        );
        Self::BitcastWordToTagged(this, Self::WordOr(this, trusted_cage_base, Self::ChangeUint32ToUint64(this, tagged)))
    }

    #[inline]
    pub unsafe fn Store(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) -> *mut Node {
        Self::Store_Node_ptr(this, rep, base, Self::IntPtrConstant(this, 0), value, write_barrier)
    }

    #[inline]
    pub unsafe fn Store_Node_ptr(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Store(Self::machine(this), StoreRepresentation::new(rep, write_barrier)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn StoreToObject(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        let access = ObjectAccess::new(MachineType::TypeForRepresentation(rep, true), write_barrier);
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            SimplifiedOperatorBuilder::StoreToObject(Self::simplified(this), &raw const access),
            object,
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn OptimizedStoreField(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: i32,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        {
            rt::local!(t_1, FieldAccess);
            Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
                this,
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    {
                        FieldAccess::ctor(
                            t_1,
                            kTaggedBase,
                            offset,
                            MaybeHandle::<Name>::new(),
                            OptionalRef::<MapRef>::new(),
                            Type::Any(),
                            MachineType::TypeForRepresentation(rep, true),
                            write_barrier,
                            c"OptimizedStoreField".as_ptr(),
                            ConstFieldInfo::None_(),
                            false,
                            kExternalPointerNullTag,
                            kTrustedPointerNullTag,
                            false,
                            false,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        );
                        t_1
                    },
                    true,
                ),
                object,
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn OptimizedStoreTrustedPointerField(
        this: *mut Self,
        object: *mut Node,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TrustedPointer(),
            write_barrier,
            c"OptimizedStoreTrustedPointerField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            tag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), access, true),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn OptimizedStoreMap(
        this: *mut Self,
        object: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForMap(write_barrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                true,
            ),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn Retain(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, CommonOperatorBuilder::Retain(Self::common(this)), value)
    }

    #[inline]
    pub unsafe fn UnalignedLoad(this: *mut Self, type_: MachineType, base: *mut Node, index: *mut Node) -> *mut Node {
        let rep = type_.representation();
        // Tagged or compressed should never be unaligned
        if MachineOperatorBuilder::UnalignedLoadSupported(Self::machine(this), rep) {
            Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
                this,
                MachineOperatorBuilder::Load(Self::machine(this), type_),
                base,
                index,
            )
        } else {
            Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
                this,
                MachineOperatorBuilder::UnalignedLoad(Self::machine(this), type_),
                base,
                index,
            )
        }
    }

    #[inline]
    pub unsafe fn UnalignedStore(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::UnalignedStore_Node_ptr(this, rep, base, Self::IntPtrConstant(this, 0), value)
    }

    #[inline]
    pub unsafe fn UnalignedStore_Node_ptr(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        // Tagged or compressed should never be unaligned
        if MachineOperatorBuilder::UnalignedStoreSupported(Self::machine(this), rep) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Store(Self::machine(this), StoreRepresentation::new(rep, kNoWriteBarrier)),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::UnalignedStore(Self::machine(this), rep),
                base,
                index,
                value,
            )
        }
    }

    /// Atomic memory operations.
    #[inline]
    pub unsafe fn AtomicLoad(
        this: *mut Self,
        rep: AtomicLoadParameters,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32AtomicLoad(Self::machine(this), rep),
            base,
            index,
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad64(
        this: *mut Self,
        rep: AtomicLoadParameters,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            // This uses Uint64() intentionally: AtomicLoad is not implemented for
            // Int64(), which is fine because the machine instruction only cares
            // about words.
            Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
                this,
                MachineOperatorBuilder::Word64AtomicLoad(Self::machine(this), rep),
                base,
                index,
            )
        } else {
            Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
                this,
                MachineOperatorBuilder::Word32AtomicPairLoad(Self::machine(this), rep.order()),
                base,
                index,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicStore(
        this: *mut Self,
        params: AtomicStoreParameters,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicStore(Self::machine(this), params),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicStore64(
        this: *mut Self,
        params: AtomicStoreParameters,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicStore(Self::machine(this), params),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairStore(Self::machine(this), params.order()),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicExchange(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicExchange(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicExchange64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicExchange(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairExchange(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicAdd(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicAdd(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicAdd64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicAdd(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairAdd(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicSub(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicSub(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicSub64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicSub(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairSub(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicAnd(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicAnd(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicAnd64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicAnd(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairAnd(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicOr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicOr(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicOr64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicOr(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairOr(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicXor(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicXor(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn AtomicXor64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            Self::AddNode_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicXor(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word32AtomicPairXor(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn AtomicCompareExchange(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        old_value: *mut Node,
        new_value: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32AtomicCompareExchange(
                Self::machine(this),
                AtomicOpParameters::new(type_, memory_access_kind::kNormal),
            ),
            base,
            index,
            old_value,
            new_value,
        )
    }

    #[inline]
    pub unsafe fn AtomicCompareExchange64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        old_value: *mut Node,
        old_value_high: *mut Node,
        new_value: *mut Node,
        new_value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::Is64(Self::machine(this)) {
            // This uses Uint64() intentionally: AtomicCompareExchange is not
            // implemented for Int64(), which is fine because the machine instruction
            // only cares about words.
            Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
                this,
                MachineOperatorBuilder::Word64AtomicCompareExchange(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), memory_access_kind::kNormal),
                ),
                base,
                index,
                old_value,
                new_value,
            )
        } else {
            Self::AddNode_Node_ptr_ca48(
                this,
                MachineOperatorBuilder::Word32AtomicPairCompareExchange(Self::machine(this)),
                base,
                index,
                old_value,
                old_value_high,
                new_value,
                new_value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn MemoryBarrier(this: *mut Self, order: AtomicMemoryOrder) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::MemoryBarrier(Self::machine(this), order))
    }

    /// Arithmetic Operations.
    #[inline]
    pub unsafe fn WordAnd(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordAnd(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordOr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordOr(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordXor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordXor(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordShl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordShl(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordShr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordShr(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordSar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordSar(Self::machine(this), shift_kind::kNormal),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordSarShiftOutZeros(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordSarShiftOutZeros(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordRor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordRor(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::WordEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn WordNotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Word32BinaryNot(this, Self::WordEqual(this, a, b))
    }

    #[inline]
    pub unsafe fn WordNot(this: *mut Self, a: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::Is32(Self::machine(this)) {
            Self::Word32BitwiseNot(this, a)
        } else {
            Self::Word64Not(this, a)
        }
    }

    #[inline]
    pub unsafe fn Word32And(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Or(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Or(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Xor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Xor(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Shl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Shl(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Shr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Shr(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Sar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Sar(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32SarShiftOutZeros(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Ror(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Ror(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32Clz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Word32Clz(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Word32Equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word32NotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Word32BinaryNot(this, Self::Word32Equal(this, a, b))
    }

    #[inline]
    pub unsafe fn Word32BitwiseNot(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::Word32Xor(this, a, Self::Int32Constant(this, -1))
    }

    #[inline]
    pub unsafe fn Word32BinaryNot(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::Word32Equal(this, a, Self::Int32Constant(this, 0))
    }

    #[inline]
    pub unsafe fn Word64And(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64And(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Or(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Or(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Xor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Xor(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Shl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Shl(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Shr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Shr(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Sar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Sar(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64Clz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Word64Clz(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Word64Equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Word64NotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Word32BinaryNot(this, Self::Word64Equal(this, a, b))
    }

    #[inline]
    pub unsafe fn Word64Not(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::Word64Xor(this, a, Self::Int64Constant(this, -1))
    }

    #[inline]
    pub unsafe fn Int32Add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32Add(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32AddWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32AddWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32Sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32SubWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32SubWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32Mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32Mul(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32MulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32MulHigh(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32MulWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32MulWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32Div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32Div(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32Mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32Mod(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint32Div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint32Div(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint32LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint32LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint32LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint32Mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint32Mod(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint32MulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint32MulHigh(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int32GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Int32LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Int32GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Int32LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Uint32GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Uint32LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Uint32GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Uint32LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Int32Neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::Int32Sub(this, Self::Int32Constant(this, 0), a)
    }

    #[inline]
    pub unsafe fn Int64Add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64Add(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64AddWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64AddWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64Sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64Sub(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64SubWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64SubWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64Mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64Mul(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64MulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64MulHigh(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint64MulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint64MulHigh(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64MulWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64MulWithOverflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64Div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64Div(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64Mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64Mod(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint64LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint64LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Uint64LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Uint64LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Int64GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Int64LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Int64GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Int64LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Uint64GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Uint64LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Uint64GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Uint64LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Int32PairAdd(
        this: *mut Self,
        a_low: *mut Node,
        a_high: *mut Node,
        b_low: *mut Node,
        b_high: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Int32PairAdd(Self::machine(this)),
            a_low,
            a_high,
            b_low,
            b_high,
        )
    }

    #[inline]
    pub unsafe fn Int32PairSub(
        this: *mut Self,
        a_low: *mut Node,
        a_high: *mut Node,
        b_low: *mut Node,
        b_high: *mut Node,
    ) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Int32PairSub(Self::machine(this)),
            a_low,
            a_high,
            b_low,
            b_high,
        )
    }

    #[inline]
    pub unsafe fn Word32Popcnt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word32Popcnt(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Word64Popcnt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Word64Popcnt(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Word32Ctz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Word32Ctz(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn Word64Ctz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Word64Ctz(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn Word32Select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word32Select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn Word64Select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Word64Select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn StackPointerGreaterThan(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::StackPointerGreaterThan(Self::machine(this), stack_check_kind::kCodeStubAssembler),
            value,
        )
    }

    #[inline]
    pub unsafe fn IntPtrAdd(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64Add(this, a, b) } else { Self::Int32Add(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrAddWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Int64AddWithOverflow(this, a, b)
        } else {
            Self::Int32AddWithOverflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn IntPtrSub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64Sub(this, a, b) } else { Self::Int32Sub(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrSubWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Int64SubWithOverflow(this, a, b)
        } else {
            Self::Int32SubWithOverflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn IntPtrMul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64Mul(this, a, b) } else { Self::Int32Mul(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrMulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64MulHigh(this, a, b) } else { Self::Int32MulHigh(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrMulWithOverflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Int64MulWithOverflow(this, a, b)
        } else {
            Self::Int32MulWithOverflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn IntPtrDiv(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64Div(this, a, b) } else { Self::Int32Div(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrMod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64Mod(this, a, b) } else { Self::Int32Mod(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrLessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64LessThan(this, a, b) } else { Self::Int32LessThan(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrLessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Int64LessThanOrEqual(this, a, b)
        } else {
            Self::Int32LessThanOrEqual(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn IntPtrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Word64Equal(this, a, b) } else { Self::Word32Equal(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrNotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Word64NotEqual(this, a, b) } else { Self::Word32NotEqual(this, a, b) }
    }

    #[inline]
    pub unsafe fn IntPtrGreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Int64GreaterThanOrEqual(this, a, b)
        } else {
            Self::Int32GreaterThanOrEqual(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn IntPtrGreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64GreaterThan(this, a, b) } else { Self::Int32GreaterThan(this, a, b) }
    }

    #[inline]
    pub unsafe fn UintPtrLessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Uint64LessThan(this, a, b) } else { Self::Uint32LessThan(this, a, b) }
    }

    #[inline]
    pub unsafe fn UintPtrLessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Uint64LessThanOrEqual(this, a, b)
        } else {
            Self::Uint32LessThanOrEqual(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn UintPtrGreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::Uint64GreaterThanOrEqual(this, a, b)
        } else {
            Self::Uint32GreaterThanOrEqual(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn UintPtrGreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Uint64GreaterThan(this, a, b) } else { Self::Uint32GreaterThan(this, a, b) }
    }

    #[inline]
    pub unsafe fn UintPtrMulHigh(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Uint64MulHigh(this, a, b) } else { Self::Uint32MulHigh(this, a, b) }
    }

    #[inline]
    pub unsafe fn Int32AbsWithOverflow(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int32AbsWithOverflow(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Int64AbsWithOverflow(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Int64AbsWithOverflow(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn IntPtrAbsWithOverflow(this: *mut Self, a: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::Int64AbsWithOverflow(this, a) } else { Self::Int32AbsWithOverflow(this, a) }
    }

    #[inline]
    pub unsafe fn Float32Add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Add(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32Sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Sub(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32Mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Mul(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32Div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Div(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32Abs(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float32Abs(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float32Neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float32Neg(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float32Equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32NotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Word32BinaryNot(this, Self::Float32Equal(this, a, b))
    }

    #[inline]
    pub unsafe fn Float32LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Float32LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Float32GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Float32LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Float32Max(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Max(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float32Min(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32Min(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Add(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Sub(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Mul(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Div(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Mod(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Max(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Max(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Min(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Min(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Abs(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Abs(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Neg(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Acos(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Acos(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Acosh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Acosh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Asin(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Asin(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Asinh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Asinh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Atan(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Atan(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Atanh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Atanh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Atan2(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Atan2(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Cbrt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Cbrt(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Cos(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Cos(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Cosh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Cosh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Exp(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Exp(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Expm1(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Expm1(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Log(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Log(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Log1p(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Log1p(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Log10(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Log10(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Log2(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Log2(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Pow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Pow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64Sin(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Sin(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Sinh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Sinh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Sqrt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Sqrt(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Tan(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Tan(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Tanh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::Float64Tanh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn Float64Equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64Equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64NotEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Word32BinaryNot(this, Self::Float64Equal(this, a, b))
    }

    #[inline]
    pub unsafe fn Float64LessThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64LessThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64LessThanOrEqual(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64GreaterThan(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Float64LessThan(this, b, a)
    }

    #[inline]
    pub unsafe fn Float64GreaterThanOrEqual(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::Float64LessThanOrEqual(this, b, a)
    }

    #[inline]
    pub unsafe fn Float32Select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Float32Select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn Float64Select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            MachineOperatorBuilder::Float64Select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    /// Conversions.
    #[inline]
    pub unsafe fn BitcastTaggedToWord(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastTaggedToWord(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastTaggedToWordForTagAndSmiBits(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastTaggedToWordForTagAndSmiBits(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastMaybeObjectToWord(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastMaybeObjectToWord(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastWordToTagged(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastWordToTagged(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastWordToTaggedSigned(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastWordToTaggedSigned(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat64ToWord32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat32ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat32ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat16RawBitsToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat16RawBitsToFloat64(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat64ToInt32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat64ToInt64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat64ToUint32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeFloat64ToUint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat32ToInt32(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat32ToInt32(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat32ToUint32(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat32ToUint32(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat64ToInt64(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat64ToInt64(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn TryTruncateFloat32ToInt64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TryTruncateFloat32ToInt64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TryTruncateFloat64ToInt64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TryTruncateFloat64ToInt64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TryTruncateFloat32ToUint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TryTruncateFloat32ToUint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TryTruncateFloat64ToUint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TryTruncateFloat64ToUint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeInt32ToInt64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn ChangeInt32ToIntPtr(this: *mut Self, a: *mut Node) -> *mut Node {
        if kSystemPointerSize == 8 { Self::ChangeInt32ToInt64(this, a) } else { a }
    }

    #[inline]
    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::ChangeUint32ToUint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat64ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateFloat64ToFloat16RawBits(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateFloat64ToFloat16RawBits(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundFloat64ToInt32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundFloat64ToInt32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundInt32ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundInt32ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundInt64ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundInt64ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundInt64ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundInt64ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundUint32ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundUint32ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundUint64ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundUint64ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn RoundUint64ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::RoundUint64ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastFloat32ToInt32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastFloat32ToInt32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastFloat64ToInt64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastFloat64ToInt64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastInt32ToFloat32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastInt32ToFloat32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn BitcastInt64ToFloat64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::BitcastInt64ToFloat64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float32RoundDown(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32RoundDown(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64RoundDown(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64RoundDown(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float32RoundUp(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32RoundUp(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64RoundUp(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64RoundUp(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float32RoundTruncate(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32RoundTruncate(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64RoundTruncate(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64RoundTruncate(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64RoundTiesAway(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64RoundTiesAway(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float32RoundTiesEven(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float32RoundTiesEven(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64RoundTiesEven(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64RoundTiesEven(Self::machine(this)).placeholder(),
            a,
        )
    }

    /// Float64 bit operations.
    #[inline]
    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64ExtractLowWord32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64ExtractHighWord32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn Float64InsertLowWord32(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64InsertLowWord32(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64InsertHighWord32(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64InsertHighWord32(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn Float64SilenceNaN(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::Float64SilenceNaN(Self::machine(this)),
            a,
        )
    }

    /// Stack operations.
    #[inline]
    pub unsafe fn LoadFramePointer(this: *mut Self) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::LoadFramePointer(Self::machine(this)))
    }

    #[inline]
    pub unsafe fn LoadParentFramePointer(this: *mut Self) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::LoadParentFramePointer(Self::machine(this)))
    }

    /// SIMD operations that are needed outside of Wasm (e.g. in swisstable).
    #[inline]
    pub unsafe fn I8x16Splat(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::I8x16Splat(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn I8x16BitMask(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::AddNode_Operator_ptr_Node_ptr_1166(this, MachineOperatorBuilder::I8x16BitMask(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn I8x16Eq(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::I8x16Eq(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn LoadStackPointer(this: *mut Self) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::LoadStackPointer(Self::machine(this)))
    }

    #[inline]
    pub unsafe fn SetStackPointer(this: *mut Self, ptr: *mut Node) {
        Self::AddNode_Operator_ptr_Node_ptr_1166(
            this,
            MachineOperatorBuilder::SetStackPointer(Self::machine(this)),
            ptr,
        );
    }

    #[inline]
    pub unsafe fn LoadRootRegister(this: *mut Self) -> *mut Node {
        Self::AddNode(this, MachineOperatorBuilder::LoadRootRegister(Self::machine(this)))
    }

    /// Pointer utilities.
    #[inline]
    pub unsafe fn LoadFromPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> *mut Node {
        Self::Load_Node_ptr(this, type_, Self::PointerConstant(this, address), Self::Int32Constant(this, offset))
    }

    #[inline]
    pub unsafe fn StoreToPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        node: *mut Node,
    ) -> *mut Node {
        Self::Store(this, rep, Self::PointerConstant(this, address), node, kNoWriteBarrier)
    }

    #[inline]
    pub unsafe fn UnalignedLoadFromPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> *mut Node {
        Self::UnalignedLoad(this, type_, Self::PointerConstant(this, address), Self::Int32Constant(this, offset))
    }

    #[inline]
    pub unsafe fn UnalignedStoreToPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        node: *mut Node,
    ) -> *mut Node {
        Self::UnalignedStore(this, rep, Self::PointerConstant(this, address), node)
    }

    #[inline]
    pub unsafe fn StringConstant(this: *mut Self, string: *const i8) -> *mut Node {
        Self::HeapConstant(
            this,
            Handle::<HeapObject>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                Isolate::factory(Self::isolate(this)),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
            )),
        )
    }

    /// Variables.
    #[inline]
    pub unsafe fn Phi_Node_ptr(this: *mut Self, rep: MachineRepresentation, n1: *mut Node, n2: *mut Node) -> *mut Node {
        Self::AddNode_Node_ptr_Node_ptr(
            this,
            CommonOperatorBuilder::Phi(Self::common(this), rep, 2),
            n1,
            n2,
            TFGraph::start(Self::graph(this)),
        )
    }

    #[inline]
    pub unsafe fn AddNode(this: *mut Self, op: *const Operator) -> *mut Node {
        Self::AddNode_i32(this, op, 0, std::ptr::null::<*mut Node>())
    }

    #[inline]
    pub unsafe fn AddNode_Operator_ptr_Node_ptr_1166(this: *mut Self, op: *const Operator, n1: *mut Node) -> *mut Node {
        let mut buffer: [*mut Node; 1] = [n1];
        Self::AddNode_i32(this, op, 1, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn AddNode_Node_ptr_ca48(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_4: *mut Node,
        args_5: *mut Node,
        args_6: *mut Node,
        args_7: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 6] = [n1, args, args_4, args_5, args_6, args_7];
        Self::AddNode_i32(this, op, (5usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn AddNode_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_4: *mut Node,
        args_5: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 4] = [n1, args, args_4, args_5];
        Self::AddNode_i32(this, op, (3usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn AddNode_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_4: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n1, args, args_4];
        Self::AddNode_i32(this, op, (2usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n1, args];
        Self::AddNode_i32(this, op, (1usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut SourcePositionTable { (*this).source_positions_ }

    /// The parameter count of the code, as specified by the call descriptor.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize {
        CallDescriptor::ParameterCount((*this).call_descriptor_)
    }

    /// Most of the time, the parameter count is static and known at
    /// code-generation time through the call descriptor. However, certain
    /// varargs JS  builtins can be used for different functions with different
    /// JS  parameter counts. In those (rare) cases, we need to obtain the actual
    /// parameter count of the function object through which the code is invoked
    /// to be able to determine the total argument count (including padding
    /// arguments), which is in turn required to pop all arguments from the stack
    /// in the function epilogue.
    ///
    /// If we're generating the code for one of these special builtins, this
    /// function will return a node containing the actual JS parameter count.
    /// Otherwise it will be nullptr.
    #[inline]
    pub unsafe fn dynamic_js_parameter_count(this: *mut Self) -> *mut Node { (*this).dynamic_js_parameter_count_ }

    #[inline]
    pub unsafe fn set_dynamic_js_parameter_count(this: *mut Self, parameter_count: *mut Node) {
        // Must be set at the start of the builtin before any call/GC can sweep an
        // unrooted dispatch table entry.
        (*this).dynamic_js_parameter_count_ = parameter_count;
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut Schedule { (*this).schedule_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineLabel {
    pub block_: *mut BasicBlock,
    pub used_: bool,
    pub bound_: bool,
    pub deferred_: bool,
}

impl rt::Destroy for RawMachineLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineLabel) { RawMachineLabel::dtor(this) }
}

pub type RawMachineLabel_Type = u32;
impl RawMachineLabel {
    pub const kDeferred: RawMachineLabel_Type = 0;
    pub const kNonDeferred: RawMachineLabel_Type = 1;

    #[inline]
    pub unsafe fn new(type_: RawMachineLabel_Type) -> Self {
        Self {
            block_: std::ptr::null_mut::<BasicBlock>(),
            used_: false,
            bound_: false,
            deferred_: type_ == Self::kDeferred,
        }
    }
}
