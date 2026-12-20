// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-interpreter-frame-state.cc, src/maglev/maglev-interpreter-frame-state.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::v8_internal::kSmiMaxValue;
use crate::lib::__algorithm::any_of::any_of_85ab;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, op_eq};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::{set_0747, set_3e82, set_PropertyKey_060a, set_ValueNode_ptr_02b1};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::base::bit_field::{
    BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_i32_0_2, base_kShift_148a0, base_kShift_185f4,
    base_kShift_26d4c, base_kShift_e82a8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::codegen::reglist_base::RegListBase_Iterator_;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::compiler::bytecode_analysis::{BytecodeLoopAssignments, LoopInfo};
use crate::src::compiler::bytecode_liveness_map::{BytecodeLivenessState, BytecodeLivenessState_Iterator_};
use crate::src::compiler::heap_refs::{ObjectData, op_shl};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::turbolev_graph_builder::{
    GraphBuildingNodeProcessor_BuildFrameState_Lambda_6278, GraphBuildingNodeProcessor_BuildFrameState_Lambda_6295,
};
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::copies::lib::tuple::get_i32_ValueNode_ptr_i32;
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::{
    BasicBlock, BasicBlock_HasPhisOrRegisterMerges_Lambda_377, BasicBlock_HasPhisOrRegisterMerges_Lambda_385,
};
use crate::src::maglev::maglev_code_generator::{
    MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1048,
    MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1072,
    MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1694,
    MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1709,
};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_deopt_frame_visitor::DeoptInfoVisitor_VisitSingleFrame_Lambda_80;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda,
    MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda, MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda,
};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_printer::{
    MaglevPrintingVisitor_Process_Lambda, PrintExceptionHandlerPoint_Lambda, PrintSingleDeoptFrame_Lambda_460,
    PrintSingleDeoptFrame_Lambda_471,
};
use crate::src::maglev::maglev_graph_serializer::{
    JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549, JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555,
};
use crate::src::maglev::maglev_ir::{
    CallKnownJSFunction, DeoptFrame, EagerDeoptInfo, InlinedAllocation, Input, Int32Constant, LazyDeoptInfo, Node,
    NodeBase, Phi, PropertyKey, UnconditionalControlNode, ValueNode, VirtualObjectList, number_conversion_mode,
    value_representation,
};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspects_Deleter, NodeInfo, NodeInfo_AlternativeNodes,
};
use crate::src::maglev::maglev_loop_peeler::{
    CloneDeoptFrame_Lambda, MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550, RewireDeoptFramePhiRefs_Lambda,
};
use crate::src::maglev::maglev_node_type::{
    IntersectType, IsEmptyNodeType, NodeType, NodeTypeIs, NodeTypeIsSmi, UnionType, node_type, node_type_is_variant,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{
    LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407,
    LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411,
};
use crate::src::maglev::maglev_regalloc::{
    StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110,
    StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114,
    StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
    StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
    StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
    StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
    StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
};
use crate::src::maglev::maglev_regalloc_data::{kAllocatableDoubleRegisterCount, kAllocatableGeneralRegisterCount};
use crate::src::maglev::maglev_register_frame_array::RegisterFrameArray;
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceVirtualObjects, Tracer, trace_color};
use crate::src::maglev::maglev_truncation::{
    PropagateTruncationProcessor_Process_Lambda_128, PropagateTruncationProcessor_Process_Lambda_133,
    PropagateTruncationProcessor_Process_Lambda_183, PropagateTruncationProcessor_Process_Lambda_188,
};
use crate::src::maglev::turbolev_escape_analysis::{
    CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda, CloneCompactInterpreterFrameState_Lambda,
    UpdateInterpretedFrame_Lambda,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSet, ZoneVector};

impl InterpreterFrameState {
    pub unsafe fn CopyFrom(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        state: *mut MergePointInterpreterFrameState,
        preserve_known_node_aspects: bool,
    ) {
        let info = MaglevCompilationUnit::info(unit) as *const MaglevCompilationInfo;
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                    t_2.live()
                });
                TraceLogger::op_shl_T::<MergePointInterpreterFrameState>(
                    TraceLogger::op_shl_i8_array_ref::<33>(
                        TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                        c"Copying frame state from merge @".as_ptr() as *const [i8; 33],
                    ),
                    state,
                );
            }
        }
        if (*this).known_node_aspects_.to_bool() {
            MergePointInterpreterFrameState::PrintVirtualObjects(state, info, *(*this).virtual_objects());
        }
        // Eagerly clear dead registers and the accumulator before populating live
        // values from the merge state. Skip dummy compilation units used by
        // SubgraphBase, where labels only merge modified variables and dominating
        // variables must remain intact in variable_frame_.
        if !MaglevCompilationUnit::is_dummy(unit) {
            let mut reg: i32 = 0;
            while reg < MaglevCompilationUnit::register_count(unit) {
                *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut (*this).frame_, Register::new(reg)) =
                    std::ptr::null_mut::<ValueNode>();
                reg = reg.wrapping_add(1);
            }
            *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut (*this).frame_, Register::virtual_accumulator()) =
                std::ptr::null_mut::<ValueNode>();
        }
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_dca2f(
            MergePointInterpreterFrameState::frame_state(state),
            unit,
            &mut InterpreterFrameState_CopyFrom_Lambda { this_: this },
        );
        if preserve_known_node_aspects {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(MergePointInterpreterFrameState::CloneKnownNodeAspects(state)).0);
        } else {
            // Move "what we know" across without copying -- we can safely mutate it
            // now, as we won't be entering this merge point again.
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(MergePointInterpreterFrameState::TakeKnownNodeAspects(state)).0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterFrameState_CopyFrom_Lambda {
    pub this_: *mut InterpreterFrameState,
}

impl InterpreterFrameState_CopyFrom_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut ValueNode, reg: Register) {
        *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut (*(*this).this_).frame_, reg) = value;
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn New(
        info: *const MaglevCompilationUnit,
        state: *const InterpreterFrameState,
        merge_offset: i32,
        predecessor_count: i32,
        predecessor: *mut BasicBlock,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) -> *mut Self {
        let mut merge_state = Zone::New_MergePointInterpreterFrameState(
            MaglevCompilationUnit::zone(info),
            info,
            merge_offset,
            predecessor_count,
            1,
            Zone::AllocateArray::<*mut BasicBlock>(MaglevCompilationUnit::zone(info), predecessor_count as usize),
            merge_point_interpreter_frame_state_basic_block_type::kDefault,
            liveness,
            context_scope_info,
        );
        let mut i: i32 = 0;
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_f0071(
            &raw mut (*merge_state).frame_state_,
            info,
            &mut MergePointInterpreterFrameState_New_Lambda {
                state,
                merge_state: &raw mut merge_state,
                i: &raw mut i,
                info,
            },
        );
        *(*merge_state).predecessors_.add(0) = predecessor;
        {
            rt::temp!(t_2, __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>);
            *t_2.p() = KnownNodeAspects::Clone_((*state).known_node_aspects_const());
            let a_1 = t_2.live();
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*merge_state).known_node_aspects_, a_1);
        }
        (*merge_state).context_scope_info_ = context_scope_info;
        merge_state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_New_Lambda {
    pub state: *const InterpreterFrameState,
    pub merge_state: *mut *mut MergePointInterpreterFrameState,
    pub i: *mut i32,
    pub info: *const MaglevCompilationUnit,
}

impl MergePointInterpreterFrameState_New_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = (*(*this).state).get(reg);
        // Initialise the alternatives list and cache the alternative
        // representations of the node.
        let per_predecessor_alternatives =
            (**(*this).merge_state).per_predecessor_alternatives_.offset(*(*this).i as isize);
        <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::ctor(per_predecessor_alternatives);
        <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::Add_Alternatives_ptr(
            per_predecessor_alternatives,
            Zone::internal_New_T_102_41a51::<MergePointInterpreterFrameState_Alternatives>(
                MaglevCompilationUnit::zone((*this).info),
                MergePointInterpreterFrameState_Alternatives::new(KnownNodeAspects::TryGetInfoFor(
                    (*(*this).state).known_node_aspects_const(),
                    *entry,
                )),
            ),
        );
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn set_context_scope_info(this: *mut Self, scope_info: ContextScopeInfo) {
        if (*v8_flags.p()).trace_maglev_scope_info.to_bool() {
            if scope_info.has_value() {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    cout.p(),
                                    c"  [ScopeInfo] set_context_scope_info: ".as_ptr(),
                                ),
                                scope_info.value().base.base,
                            ),
                            c" at merge point ".as_ptr(),
                        ),
                        Self::merge_offset(this),
                    ),
                    c"\n".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            cout.p(),
                            c"  [ScopeInfo] set_context_scope_info: <empty> at merge point ".as_ptr(),
                        ),
                        Self::merge_offset(this),
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
        (*this).context_scope_info_ = scope_info;
    }

    pub unsafe fn set_is_resumable_loop(this: *mut Self, graph: *mut Graph) {
        Graph::set_may_have_unreachable_blocks(graph, true);
        (*this).bitfield_ = BitField_bool_2_1::update_u32_bool::<
            { BitField_bool_2_1::base_kMask_79836 },
            { base_kShift_e82a8 },
        >((*this).bitfield_, true);
    }

    pub unsafe fn NewForLoop(
        info: *const MaglevCompilationUnit,
        is_inline: bool,
        mut graph: *mut Graph,
        merge_offset: i32,
        predecessor_count: i32,
        liveness: *const BytecodeLivenessState,
        loop_info: *const LoopInfo,
        has_been_peeled: bool,
    ) -> *mut LoopMergePointInterpreterFrameState {
        let mut state = Zone::New_c8a8(
            MaglevCompilationUnit::zone(info),
            info,
            merge_offset,
            predecessor_count,
            0,
            Zone::AllocateArray::<*mut BasicBlock>(MaglevCompilationUnit::zone(info), predecessor_count as usize),
            liveness,
        );
        (*state).base.bitfield_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*state).base.bitfield_, has_been_peeled);
        if LoopInfo::resumable(loop_info) && !is_inline && !Graph::is_osr(graph) {
            // Note that inlined and OSR'd loops are never resumable:
            //
            //  - for generators, we only inline the part of the function that sets up
            //  the generator, which suspends right away without ever reaching any loop
            //  (which means that even if the generator function did contain resumable
            //  loops, they are now unreachable).
            //
            //  - for async functions, suspending is done with SuspendGenerator, but
            //  once inlined it actually just returns a Promise to the caller, which
            //  will take care of awaiting this Promise, which will resume in a
            //  non-inlined version of the function.
            //
            //  - for OSR, we can never enter the OSR'd code via a resume path (we only
            //  enter via the OSR loop header from the interpreter). Therefore, all
            //  resume blocks are dead and not built, and we don't need to treat loops
            //  as resumable (which would unnecessarily clear registers).
            {
                rt::temp!(t_2, __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>);
                *t_2.p() = KnownNodeAspects::New(Graph::kna_pool(graph));
                let a_1 = t_2.live();
                __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*state).base.known_node_aspects_, a_1);
            }
            Self::set_is_resumable_loop(state as *mut Self, graph);
        }
        let assignments = LoopInfo::assignments_const(loop_info);
        let frame_state = &raw mut (*state).base.frame_state_;
        let mut i: i32 = 0;
        CompactInterpreterFrameState::maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_137_f317b(
            frame_state,
            info,
            &mut MergePointInterpreterFrameState_NewForLoop_Lambda_158 {
                assignments,
                state: &raw mut state,
                info,
                graph: &raw mut graph,
                i: &raw mut i,
            },
        );
        *CompactInterpreterFrameState::context(frame_state, info) = std::ptr::null_mut::<ValueNode>();
        if Self::is_resumable_loop(state as *const Self) {
            // While contexts are always the same at specific locations, resumable loops
            // do have different nodes to set the context across resume points. Create a
            // phi for them.
            let context_phi =
                Self::NewLoopPhi(state as *mut Self, MaglevCompilationUnit::zone(info), Register::current_context());
            *CompactInterpreterFrameState::context(frame_state, info) = context_phi;
        }
        CompactInterpreterFrameState::maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_156_0c8a2(
            frame_state,
            info,
            &mut MergePointInterpreterFrameState_NewForLoop_Lambda_183 { assignments, state: &raw mut state, info },
        );
        state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_NewForLoop_Lambda_158 {
    pub assignments: *const BytecodeLoopAssignments,
    pub state: *mut *mut LoopMergePointInterpreterFrameState,
    pub info: *const MaglevCompilationUnit,
    pub graph: *mut *mut Graph,
    pub i: *mut i32,
}

impl MergePointInterpreterFrameState_NewForLoop_Lambda_158 {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = std::ptr::null_mut::<ValueNode>();
        if BytecodeLoopAssignments::ContainsParameter((*this).assignments, reg.ToParameterIndex()) {
            *entry = MergePointInterpreterFrameState::NewLoopPhi(
                *(*this).state as *mut MergePointInterpreterFrameState,
                MaglevCompilationUnit::zone((*this).info),
                reg,
            );
        } else if MergePointInterpreterFrameState::is_resumable_loop(
            *(*this).state as *const MergePointInterpreterFrameState,
        ) {
            // Copy initial values out of the graph parameters. Resumable loops
            // are never inlined, so those are the function's own parameters.
            *entry = *ZoneVector::<*mut ValueNode>::op_index(
                Graph::parameters(*(*this).graph),
                reg.ToParameterIndex() as usize,
            );
            // Initialise the alternatives list for this value.
            <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::ctor(
                (**(*this).state).base.per_predecessor_alternatives_.offset(*(*this).i as isize),
            );
        }
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_NewForLoop_Lambda_183 {
    pub assignments: *const BytecodeLoopAssignments,
    pub state: *mut *mut LoopMergePointInterpreterFrameState,
    pub info: *const MaglevCompilationUnit,
}

impl MergePointInterpreterFrameState_NewForLoop_Lambda_183 {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = std::ptr::null_mut::<ValueNode>();
        if BytecodeLoopAssignments::ContainsLocal((*this).assignments, reg.index()) {
            *entry = MergePointInterpreterFrameState::NewLoopPhi(
                *(*this).state as *mut MergePointInterpreterFrameState,
                MaglevCompilationUnit::zone((*this).info),
                reg,
            );
        }
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn NewForPeel(
        info: *const MaglevCompilationUnit,
        template_state: *const Self,
        predecessors: *mut *mut BasicBlock,
        predecessor_count: i32,
    ) -> *mut Self {
        let state = Zone::New_MergePointInterpreterFrameState(
            MaglevCompilationUnit::zone(info),
            info,
            Self::merge_offset(template_state),
            predecessor_count,
            predecessor_count,
            predecessors,
            merge_point_interpreter_frame_state_basic_block_type::kDefault,
            CompactInterpreterFrameState::liveness(&raw const (*template_state).frame_state_),
            (*template_state).context_scope_info_,
        );
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_daf11(
            &raw mut (*state).frame_state_,
            info,
            &mut MergePointInterpreterFrameState_NewForPeel_Lambda { template_state, info },
        );
        if !op_eq::<KnownNodeAspects, KnownNodeAspects_Deleter>(
            (*template_state).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*state).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::Clone_((*template_state).known_node_aspects_.op_arrow())).0);
        }
        state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_NewForPeel_Lambda {
    pub template_state: *const MergePointInterpreterFrameState,
    pub info: *const MaglevCompilationUnit,
}

impl MergePointInterpreterFrameState_NewForPeel_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, reg: Register) {
        *dst = CompactInterpreterFrameState::GetValueOf(
            &raw const (*(*this).template_state).frame_state_,
            reg,
            (*this).info,
        );
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn NewForCatchBlock(
        unit: *const MaglevCompilationUnit,
        liveness: *const BytecodeLivenessState,
        handler_offset: i32,
        was_used: bool,
        context_register: Register,
        graph: *mut Graph,
        context_scope_info: ContextScopeInfo,
    ) -> *mut Self {
        let zone = MaglevCompilationUnit::zone(unit);
        let state = Zone::New_MergePointInterpreterFrameState(
            zone,
            unit,
            handler_offset,
            0,
            0,
            std::ptr::null_mut::<*mut BasicBlock>(),
            if was_used {
                merge_point_interpreter_frame_state_basic_block_type::kExceptionHandlerStart
            } else {
                merge_point_interpreter_frame_state_basic_block_type::kUnusedExceptionHandlerStart
            },
            liveness,
            context_scope_info,
        );
        let frame_state = &raw mut (*state).frame_state_;
        // If the accumulator is live, the ExceptionPhi associated to it is the
        // first one in the block. That ensures it gets kReturnValue0 in the
        // register allocator. See
        // StraightForwardRegisterAllocator::AllocateRegisters.
        if BytecodeLivenessState::AccumulatorIsLive(CompactInterpreterFrameState::liveness(frame_state)) {
            *CompactInterpreterFrameState::accumulator(frame_state, unit) =
                Self::NewExceptionPhi(state, zone, Register::virtual_accumulator());
        }
        CompactInterpreterFrameState::ForEachRegister_Lambda(
            frame_state,
            unit,
            &mut MergePointInterpreterFrameState_NewForCatchBlock_Lambda { _empty: 0 },
        );
        *(*state).catch_block_context_register_() = context_register;
        state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_NewForCatchBlock_Lambda {
    pub _empty: u8,
}

impl MergePointInterpreterFrameState_NewForCatchBlock_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = std::ptr::null_mut::<ValueNode>();
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn ctor(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut BasicBlock,
        type_: MergePointInterpreterFrameState_BasicBlockType,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) {
        (*this).unit_ = info;
        (*this).predecessor_count_ = predecessor_count as u32;
        (*this).predecessors_so_far_ = predecessors_so_far as u32;
        (*this).bitfield_ = BitField_i32_0_2::base_encode_T_645d9::<{ base_kShift_185f4 }>(type_)
            | BitField_bool_4_1::base_encode_bool_2f93b::<{ base_kShift_148a0 }>(MaglevCompilationUnit::is_inline(
                info,
            ));
        (*this).merge_offset_ = merge_offset;
        (*this).predecessors_ = predecessors;
        <ThreadedListBase<Phi>>::ctor(&raw mut (*this).phis_);
        (*this).frame_state_ = CompactInterpreterFrameState::new(info, liveness);
        (*this).known_node_aspects_ =
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        (*this).context_scope_info_ = context_scope_info;
        (*this).per_predecessor_alternatives_ = if type_
            == merge_point_interpreter_frame_state_basic_block_type::kExceptionHandlerStart
            || type_ == merge_point_interpreter_frame_state_basic_block_type::kUnusedExceptionHandlerStart
        {
            std::ptr::null_mut::<ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>()
        } else {
            Zone::AllocateArray::<ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>(
                MaglevCompilationUnit::zone(info),
                CompactInterpreterFrameState::size(&raw const (*this).frame_state_, info),
            )
        };
        (*this).register_state_ = std::ptr::null_mut::<MergePointRegisterState>();
    }
}

pub unsafe fn PrintBeforeMerge(
    graph: *mut Graph,
    is_tracing: bool,
    current_value: *mut ValueNode,
    unmerged_value: *mut ValueNode,
    reg: Register,
    kna: *const KnownNodeAspects,
) {
    if !is_tracing {
        return;
    }
    rt::local!(logger, TraceLogger);
    {
        rt::temp!(t_1, Tracer);
        Tracer::ctor_MaglevCompilationInfo_ptr(t_1.p(), Graph::compilation_info(graph));
        TraceLogger::ctor(logger, t_1.live());
    }
    let _logger = rt::guard(logger);
    {
        rt::temp!(t_2, basic_string<i8>);
        TraceLogger::op_shl_i8_array_ref::<2>(
            TraceLogger::op_shl_PrintNodeLabel(
                TraceLogger::op_shl_i8_array_ref::<3>(
                    TraceLogger::op_shl_string(
                        TraceLogger::op_shl_i8_array_ref::<3>(logger, c"  ".as_ptr() as *const [i8; 3]),
                        {
                            Register::ToString(t_2.p(), &raw const reg);
                            t_2.live()
                        },
                    ),
                    c": ".as_ptr() as *const [i8; 3],
                ),
                &PrintNodeLabel::new(&raw const (*current_value).base.base),
            ),
            c"<".as_ptr() as *const [i8; 2],
        );
    }
    if !kna.is_null() && !current_value.is_null() {
        let cur_info = KnownNodeAspects::TryGetInfoFor(kna, current_value);
        if !cur_info.is_null() {
            TraceLogger::op_shl_NodeType(logger, &NodeInfo::type_(cur_info));
            if NodeInfo::possible_maps_are_known(cur_info) {
                TraceLogger::op_shl_usize(
                    TraceLogger::op_shl_i8_array_ref::<2>(logger, c" ".as_ptr() as *const [i8; 2]),
                    (*NodeInfo::possible_maps(cur_info)).size::<ObjectData>(),
                );
            }
        }
    }
    TraceLogger::op_shl_i8_array_ref::<2>(
        TraceLogger::op_shl_PrintNodeLabel(
            TraceLogger::op_shl_i8_array_ref::<6>(logger, c"> <- ".as_ptr() as *const [i8; 6]),
            &PrintNodeLabel::new(&raw const (*unmerged_value).base.base),
        ),
        c"<".as_ptr() as *const [i8; 2],
    );
    if !kna.is_null() && !current_value.is_null() {
        let in_info = KnownNodeAspects::TryGetInfoFor(kna, unmerged_value);
        if !in_info.is_null() {
            TraceLogger::op_shl_NodeType(logger, &NodeInfo::type_(in_info));
            if NodeInfo::possible_maps_are_known(in_info) {
                TraceLogger::op_shl_usize(
                    TraceLogger::op_shl_i8_array_ref::<2>(logger, c" ".as_ptr() as *const [i8; 2]),
                    (*NodeInfo::possible_maps(in_info)).size::<ObjectData>(),
                );
            }
        }
    }
    TraceLogger::op_shl_i8_array_ref::<2>(logger, c">".as_ptr() as *const [i8; 2]);
}

pub unsafe fn PrintAfterMerge(
    graph: *mut Graph,
    is_tracing: bool,
    merged_value: *mut ValueNode,
    kna: *const KnownNodeAspects,
) {
    if !is_tracing {
        return;
    }
    rt::local!(logger, TraceLogger);
    {
        rt::temp!(t_1, Tracer);
        Tracer::ctor_MaglevCompilationInfo_ptr(t_1.p(), Graph::compilation_info(graph));
        TraceLogger::ctor(logger, t_1.live());
    }
    let _logger = rt::guard(logger);
    TraceLogger::op_shl_i8_array_ref::<2>(
        TraceLogger::op_shl_PrintNode(
            TraceLogger::op_shl_i8_array_ref::<3>(
                TraceLogger::op_shl_PrintNodeLabel(
                    TraceLogger::op_shl_i8_array_ref::<5>(logger, c" => ".as_ptr() as *const [i8; 5]),
                    &PrintNodeLabel::new(&raw const (*merged_value).base.base),
                ),
                c": ".as_ptr() as *const [i8; 3],
            ),
            &PrintNode::new(&raw const (*merged_value).base.base, false, false),
        ),
        c"<".as_ptr() as *const [i8; 2],
    );
    if !kna.is_null() {
        let out_info = KnownNodeAspects::TryGetInfoFor(kna, merged_value);
        if !out_info.is_null() {
            TraceLogger::op_shl_NodeType(logger, &NodeInfo::type_(out_info));
            if NodeInfo::possible_maps_are_known(out_info) {
                TraceLogger::op_shl_usize(
                    TraceLogger::op_shl_i8_array_ref::<2>(logger, c" ".as_ptr() as *const [i8; 2]),
                    (*NodeInfo::possible_maps(out_info)).size::<ObjectData>(),
                );
            }
        }
    }
    TraceLogger::op_shl_i8_array_ref::<2>(logger, c">".as_ptr() as *const [i8; 2]);
}

impl MergePointInterpreterFrameState {
    pub unsafe fn MergePhis(
        this: *mut Self,
        mut graph: *mut Graph,
        mut is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        mut optimistic_loop_phis: bool,
    ) {
        let mut i: i32 = 0;
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_10062(
            &raw mut (*this).frame_state_,
            compilation_unit,
            &mut MergePointInterpreterFrameState_MergePhis_Lambda {
                graph: &raw mut graph,
                is_tracing: &raw mut is_tracing,
                unmerged,
                this_: this,
                i: &raw mut i,
                optimistic_loop_phis: &raw mut optimistic_loop_phis,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_MergePhis_Lambda {
    pub graph: *mut *mut Graph,
    pub is_tracing: *mut bool,
    pub unmerged: *mut InterpreterFrameState,
    pub this_: *mut MergePointInterpreterFrameState,
    pub i: *mut i32,
    pub optimistic_loop_phis: *mut bool,
}

impl MergePointInterpreterFrameState_MergePhis_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut *mut ValueNode, reg: Register) {
        PrintBeforeMerge(
            *(*this).graph,
            *(*this).is_tracing,
            *value,
            (*(*this).unmerged).get(reg),
            reg,
            (*(*this).this_).known_node_aspects_.get(),
        );
        *value = MergePointInterpreterFrameState::MergeValue(
            (*this).this_,
            *(*this).graph,
            reg,
            InterpreterFrameState::known_node_aspects((*this).unmerged),
            *value,
            (*(*this).unmerged).get(reg),
            (*(*this).this_).per_predecessor_alternatives_.offset(*(*this).i as isize),
            *(*this).optimistic_loop_phis,
        );
        PrintAfterMerge(*(*this).graph, *(*this).is_tracing, *value, (*(*this).this_).known_node_aspects_.get());
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn InitializeLoop(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        context_scope_info: ContextScopeInfo,
        optimistic_initial_state: bool,
        loop_effects: *mut LoopEffects,
    ) {
        (*this).context_scope_info_ = context_scope_info;
        *(*this).predecessors_.offset((*this).predecessors_so_far_ as isize) = predecessor;
        // DCHECK_NULL(known_node_aspects_);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::CloneForLoopHeader(InterpreterFrameState::known_node_aspects(unmerged), optimistic_initial_state, loop_effects)).0);
        LoopMergePointInterpreterFrameState::InitializeLoopEffectEpoch(
            Self::AsLoopHeader(this),
            (*this).known_node_aspects_.op_deref(),
        );
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                    t_2.live()
                });
                TraceLogger::op_shl_i8_array_ref::<14>(
                    TraceLogger::op_shl_const_i8_ptr(
                        TraceLogger::op_shl_i8_array_ref::<14>(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"Initializing ".as_ptr() as *const [i8; 14],
                        ),
                        if optimistic_initial_state { c"optimistic ".as_ptr() } else { rt::EMPTY.as_ptr() },
                    ),
                    c"loop state...".as_ptr() as *const [i8; 14],
                );
            }
        }
        Self::MergePhis(this, graph, is_tracing, compilation_unit, unmerged, predecessor, optimistic_initial_state);
        (*this).predecessors_so_far_ = 1;
    }

    pub unsafe fn InitializeWithBasicBlock(this: *mut Self, block: *mut BasicBlock) {
        let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(&raw mut (*this).phis_);
        let end_1 = <ThreadedListBase<Phi>>::end(&raw mut (*this).phis_);
        while !begin_1.op_eq(end_1) {
            let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
            NodeBase::set_owner(&raw mut (*phi).base.base, block);
            <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
        }
    }

    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn Merge(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        context_scope_info: ContextScopeInfo,
    ) {
        let _cmp = CmpLTImpl_u32_u32((*this).predecessors_so_far_, (*this).predecessor_count_);
        rt::check!(_cmp, V8_Fatal, c"predecessors_so_far_ < predecessor_count_");
        *(*this).predecessors_.offset((*this).predecessors_so_far_ as isize) = predecessor;
        if op_eq::<KnownNodeAspects, KnownNodeAspects_Deleter>(
            (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            Self::InitializeLoop(
                this,
                graph,
                is_tracing,
                compilation_unit,
                unmerged,
                predecessor,
                context_scope_info,
                false,
                std::ptr::null_mut::<LoopEffects>(),
            );
            return;
        }
        if !Self::has_context_scope_info(this) {
            Self::set_context_scope_info(this, context_scope_info);
        }
        KnownNodeAspects::Merge(
            (*this).known_node_aspects_.op_arrow(),
            InterpreterFrameState::known_node_aspects(unmerged),
            Graph::zone(graph),
        );
        if is_tracing {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), Graph::compilation_info(graph));
                    t_2.live()
                });
                TraceLogger::op_shl_i8_array_ref::<11>(
                    TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                    c"Merging...".as_ptr() as *const [i8; 11],
                );
            }
            Self::PrintVirtualObjects(this, Graph::compilation_info(graph), *(*unmerged).virtual_objects());
        }
        Self::MergePhis(
            this,
            graph,
            is_tracing,
            compilation_unit,
            unmerged,
            predecessor,
            /* optimistic_loop_phis= */ false,
        );
        (*this).predecessors_so_far_ = (*this).predecessors_so_far_.wrapping_add(1);
    }
}

impl LoopMergePointInterpreterFrameState {
    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn MergeLoop(
        this: *mut Self,
        mut graph: *mut Graph,
        mut is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        loop_end_state: *mut InterpreterFrameState,
        loop_end_block: *mut BasicBlock,
        backedge_deopt_frame: *mut DeoptFrame,
    ) {
        // This should be the last predecessor we try to merge.
        *(*this).base.predecessors_.offset((*this).base.predecessor_count_.wrapping_sub(1) as isize) = loop_end_block;
        if !MergePointInterpreterFrameState::is_resumable_loop(this as *const MergePointInterpreterFrameState)
            && (MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph))
                || (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).is_non_eager_inlining_enabled)
        {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).backedge_known_node_aspects_, &mut rt::scoped(KnownNodeAspects::Clone_(InterpreterFrameState::known_node_aspects(loop_end_state))).0);
        }
        (*this).backedge_deopt_frame_ = backedge_deopt_frame;
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                    t_2.live()
                });
                TraceLogger::op_shl_i8_array_ref::<25>(
                    TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                    c"Merging loop backedge...".as_ptr() as *const [i8; 25],
                );
            }
        }
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_88ec1(
            &raw mut (*this).base.frame_state_,
            compilation_unit,
            &mut LoopMergePointInterpreterFrameState_MergeLoop_Lambda {
                graph: &raw mut graph,
                is_tracing: &raw mut is_tracing,
                loop_end_state,
                this_: this,
            },
        );
        (*this).base.predecessors_so_far_ = (*this).base.predecessors_so_far_.wrapping_add(1);
        // Non-optimistic loops already transferred known_node_aspects_ to the loop
        // header block via TakeKnownNodeAspects() in ProcessMergePoint.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState_MergeLoop_Lambda {
    pub graph: *mut *mut Graph,
    pub is_tracing: *mut bool,
    pub loop_end_state: *mut InterpreterFrameState,
    pub this_: *mut LoopMergePointInterpreterFrameState,
}

impl LoopMergePointInterpreterFrameState_MergeLoop_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut ValueNode, reg: Register) {
        PrintBeforeMerge(
            *(*this).graph,
            *(*this).is_tracing,
            value,
            (*(*this).loop_end_state).get(reg),
            reg,
            (*(*this).this_).base.known_node_aspects_.get(),
        );
        MergePointInterpreterFrameState::MergeLoopValue(
            (*this).this_ as *mut MergePointInterpreterFrameState,
            *(*this).graph,
            *(*this).is_tracing,
            reg,
            InterpreterFrameState::known_node_aspects((*this).loop_end_state),
            value,
            (*(*this).loop_end_state).get(reg),
        );
        PrintAfterMerge(*(*this).graph, *(*this).is_tracing, value, (*(*this).this_).base.known_node_aspects_.get());
    }
}

impl LoopMergePointInterpreterFrameState {
    /// Merges a frame-state that might not be mergable, in which case we need to
    /// re-compile the loop again. Calls FinishBlock only if the merge succeeded.
    pub unsafe fn TryMergeLoop(
        this: *mut Self,
        mut broker: *mut JSHeapBroker,
        mut graph: *mut Graph,
        mut is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        loop_end_state: *mut InterpreterFrameState,
        FinishBlock: *const __Cr_function_7c2b3<*mut BasicBlock>,
        backedge_deopt_frame: *mut DeoptFrame,
    ) -> bool {
        // This should be the last predecessor we try to merge.
        // TODO(olivf): This could be done faster by consulting loop_effects_
        if !KnownNodeAspects::IsCompatibleWithLoopHeader(
            InterpreterFrameState::known_node_aspects(loop_end_state),
            (*this).base.known_node_aspects_.op_deref(),
        ) {
            let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
            if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info)
            {
                {
                    rt::temp!(t_2, Tracer);
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                        t_2.live()
                    });
                    TraceLogger::op_shl_i8_array_ref::<41>(
                        TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kRed),
                        c"Merging failed, peeling loop instead... ".as_ptr() as *const [i8; 41],
                    );
                }
            }
            return false;
        }
        let mut phis_can_merge = true;
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_c3e7e(
            &raw mut (*this).base.frame_state_,
            compilation_unit,
            &mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455 {
                this_: this,
                broker: &raw mut broker,
                loop_end_state,
                compilation_unit,
                phis_can_merge: &raw mut phis_can_merge,
            },
        );
        if !phis_can_merge {
            return false;
        }
        if !MergePointInterpreterFrameState::is_resumable_loop(this as *const MergePointInterpreterFrameState)
            && (MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph))
                || (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).is_non_eager_inlining_enabled)
        {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).backedge_known_node_aspects_, &mut rt::scoped(KnownNodeAspects::Clone_(InterpreterFrameState::known_node_aspects(loop_end_state))).0);
        }
        (*this).backedge_deopt_frame_ = backedge_deopt_frame;
        let loop_end_block = __Cr_function_7c2b3::<*mut BasicBlock>::call(FinishBlock);
        let input = (*this).base.predecessor_count_.wrapping_sub(1) as i32;
        BasicBlock::set_predecessor_id(loop_end_block, input);
        *(*this).base.predecessors_.offset(input as isize) = loop_end_block;
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_4, Tracer);
                rt::temp!(t_3, TraceLogger);
                TraceLogger::ctor(t_3.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_4.p(), info);
                    t_4.live()
                });
                TraceLogger::op_shl_i8_array_ref::<49>(
                    TraceLogger::op_shl_TraceColor(t_3.live(), trace_color::kRed),
                    c"Next peeling not needed due to compatible state.".as_ptr() as *const [i8; 49],
                );
            }
        }
        CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_4fc63(
            &raw mut (*this).base.frame_state_,
            compilation_unit,
            &mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494 {
                graph: &raw mut graph,
                is_tracing: &raw mut is_tracing,
                loop_end_state,
                this_: this,
            },
        );
        (*this).base.predecessors_so_far_ = (*this).base.predecessors_so_far_.wrapping_add(1);
        MergePointInterpreterFrameState::ClearKnownNodeAspects(this as *mut MergePointInterpreterFrameState);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455 {
    pub this_: *mut LoopMergePointInterpreterFrameState,
    pub broker: *mut *mut JSHeapBroker,
    pub loop_end_state: *mut InterpreterFrameState,
    pub compilation_unit: *mut MaglevCompilationUnit,
    pub phis_can_merge: *mut bool,
}

impl LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut ValueNode, reg: Register) {
        if !NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(&raw const (*value).base.base) {
            return;
        }
        let phi = NodeBase::Cast::<Phi>(&raw mut (*value).base.base);
        if !Phi::is_loop_phi(phi) {
            return;
        }
        if Phi::merge_state(phi) != (*this).this_ as *mut MergePointInterpreterFrameState {
            return;
        }
        let old_type = KnownNodeAspects::GetTypeUnchecked(
            (*(*this).this_).base.known_node_aspects_.op_arrow(),
            *(*this).broker,
            phi as *mut ValueNode,
        );
        if old_type != node_type::kUnknown {
            let new_type = KnownNodeAspects::GetTypeUnchecked(
                InterpreterFrameState::known_node_aspects((*this).loop_end_state),
                *(*this).broker,
                (*(*this).loop_end_state).get(reg),
            );
            // TODO(428667907): Ideally we should bail out early for the kNone type.
            if !NodeTypeIs(new_type, old_type, node_type_is_variant::kAllowNone) {
                if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                    {
                        rt::temp!(t_2, Tracer);
                        rt::temp!(t_1, TraceLogger);
                        TraceLogger::ctor(t_1.p(), {
                            Tracer::ctor_MaglevCompilationInfo_ptr(
                                t_2.p(),
                                MaglevCompilationUnit::info((*this).compilation_unit),
                            );
                            t_2.live()
                        });
                        TraceLogger::op_shl_i32(
                            TraceLogger::op_shl_i8_array_ref::<7>(
                                TraceLogger::op_shl_NodeType(
                                    TraceLogger::op_shl_i8_array_ref::<7>(
                                        TraceLogger::op_shl_NodeType(
                                            TraceLogger::op_shl_i8_array_ref::<14>(
                                                t_1.live(),
                                                c"Cannot merge ".as_ptr() as *const [i8; 14],
                                            ),
                                            &raw const new_type,
                                        ),
                                        c" into ".as_ptr() as *const [i8; 7],
                                    ),
                                    &raw const old_type,
                                ),
                                c" for r".as_ptr() as *const [i8; 7],
                            ),
                            reg.index(),
                        );
                    }
                }
                *(*this).phis_can_merge = false;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494 {
    pub graph: *mut *mut Graph,
    pub is_tracing: *mut bool,
    pub loop_end_state: *mut InterpreterFrameState,
    pub this_: *mut LoopMergePointInterpreterFrameState,
}

impl LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut ValueNode, reg: Register) {
        PrintBeforeMerge(
            *(*this).graph,
            *(*this).is_tracing,
            value,
            (*(*this).loop_end_state).get(reg),
            reg,
            (*(*this).this_).base.known_node_aspects_.get(),
        );
        MergePointInterpreterFrameState::MergeLoopValue(
            (*this).this_ as *mut MergePointInterpreterFrameState,
            *(*this).graph,
            *(*this).is_tracing,
            reg,
            InterpreterFrameState::known_node_aspects((*this).loop_end_state),
            value,
            (*(*this).loop_end_state).get(reg),
        );
        PrintAfterMerge(*(*this).graph, *(*this).is_tracing, value, (*(*this).this_).base.known_node_aspects_.get());
    }
}

impl MergePointInterpreterFrameState {
    /// Merges an unmerged framestate into a possibly merged framestate at the
    /// start of the target catchblock.
    pub unsafe fn MergeThrow(
        this: *mut Self,
        mut graph: *mut Graph,
        mut is_tracing: bool,
        handler_frame: *const InterpreterFrameState,
        known_node_aspects: *const KnownNodeAspects,
        handler_unit: *const MaglevCompilationUnit,
    ) {
        // We don't count total predecessors on exception handlers, but we do want to
        // special case the first predecessor so we do count predecessors_so_far
        let info = MaglevCompilationUnit::info(handler_unit) as *const MaglevCompilationInfo;
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                    t_2.live()
                });
                TraceLogger::op_shl_T::<Self>(
                    TraceLogger::op_shl_i8_array_ref::<33>(
                        TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                        c"Merging into exception handler @".as_ptr() as *const [i8; 33],
                    ),
                    this,
                );
            }
        }
        Self::PrintVirtualObjects(this, info, *KnownNodeAspects::virtual_objects_const(known_node_aspects));
        if op_eq::<KnownNodeAspects, KnownNodeAspects_Deleter>(
            (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::Clone_(known_node_aspects)).0);
        } else {
            KnownNodeAspects::Merge((*this).known_node_aspects_.op_arrow(), known_node_aspects, Graph::zone(graph));
        }
        CompactInterpreterFrameState::maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_137_29ade(
            &raw mut (*this).frame_state_,
            handler_unit,
            &mut MergePointInterpreterFrameState_MergeThrow_Lambda_529 {
                graph: &raw mut graph,
                is_tracing: &raw mut is_tracing,
                handler_frame,
                this_: this,
                known_node_aspects,
            },
        );
        CompactInterpreterFrameState::maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_156_1bc83(
            &raw mut (*this).frame_state_,
            handler_unit,
            &mut MergePointInterpreterFrameState_MergeThrow_Lambda_537 {
                graph: &raw mut graph,
                is_tracing: &raw mut is_tracing,
                handler_frame,
                this_: this,
                known_node_aspects,
            },
        );
        // Pick out the context value from the incoming registers.
        // TODO(leszeks): This should be the same for all incoming states, but we lose
        // the identity for generator-restored context. If generator value restores
        // were handled differently, we could avoid emitting a Phi here.
        let context = CompactInterpreterFrameState::context(&raw mut (*this).frame_state_, handler_unit);
        PrintBeforeMerge(
            graph,
            is_tracing,
            *context,
            (*handler_frame).get(*(*this).catch_block_context_register_()),
            *(*this).catch_block_context_register_(),
            (*this).known_node_aspects_.get(),
        );
        *context = Self::MergeValue(
            this,
            graph,
            *(*this).catch_block_context_register_(),
            known_node_aspects,
            *context,
            (*handler_frame).get(*(*this).catch_block_context_register_()),
            std::ptr::null_mut::<ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>(),
            false,
        );
        PrintAfterMerge(graph, is_tracing, *context, (*this).known_node_aspects_.get());
        (*this).predecessors_so_far_ = (*this).predecessors_so_far_.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_MergeThrow_Lambda_529 {
    pub graph: *mut *mut Graph,
    pub is_tracing: *mut bool,
    pub handler_frame: *const InterpreterFrameState,
    pub this_: *mut MergePointInterpreterFrameState,
    pub known_node_aspects: *const KnownNodeAspects,
}

impl MergePointInterpreterFrameState_MergeThrow_Lambda_529 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut *mut ValueNode, reg: Register) {
        PrintBeforeMerge(
            *(*this).graph,
            *(*this).is_tracing,
            *value,
            (*(*this).handler_frame).get(reg),
            reg,
            (*(*this).this_).known_node_aspects_.get(),
        );
        *value = MergePointInterpreterFrameState::MergeValue(
            (*this).this_,
            *(*this).graph,
            reg,
            (*this).known_node_aspects,
            *value,
            (*(*this).handler_frame).get(reg),
            std::ptr::null_mut::<ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>(),
            false,
        );
        PrintAfterMerge(*(*this).graph, *(*this).is_tracing, *value, (*(*this).this_).known_node_aspects_.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_MergeThrow_Lambda_537 {
    pub graph: *mut *mut Graph,
    pub is_tracing: *mut bool,
    pub handler_frame: *const InterpreterFrameState,
    pub this_: *mut MergePointInterpreterFrameState,
    pub known_node_aspects: *const KnownNodeAspects,
}

impl MergePointInterpreterFrameState_MergeThrow_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut *mut ValueNode, reg: Register) {
        PrintBeforeMerge(
            *(*this).graph,
            *(*this).is_tracing,
            *value,
            (*(*this).handler_frame).get(reg),
            reg,
            (*(*this).this_).known_node_aspects_.get(),
        );
        *value = MergePointInterpreterFrameState::MergeValue(
            (*this).this_,
            *(*this).graph,
            reg,
            (*this).known_node_aspects,
            *value,
            (*(*this).handler_frame).get(reg),
            std::ptr::null_mut::<ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>(),
            false,
        );
        PrintAfterMerge(*(*this).graph, *(*this).is_tracing, *value, (*(*this).this_).known_node_aspects_.get());
    }
}

pub unsafe fn FromInt32ToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    if NodeBase::Is::<{ NodeBase::opcode_of_Int32Constant }>(&raw const (*value).base.base) {
        let constant = Int32Constant::value(NodeBase::Cast::<Int32Constant>(&raw mut (*value).base.base));
        if Smi::IsValid_i32(constant) {
            return &raw mut (*Graph::GetSmiConstant(graph, constant)).base.base.base.base;
        }
    }
    let tagged: *mut ValueNode = if NodeBase::Is::<{ NodeBase::opcode_of_StringLength }>(&raw const (*value).base.base)
        || NodeBase::Is::<{ NodeBase::opcode_of_fc53 }>(&raw const (*value).base.base)
    {
        const { assert!(String_::kMaxLength <= kSmiMaxValue as u32, "String length must fit into a Smi") };
        NodeBase::New_UnsafeSmiTagInt32_initializer_list_ValueNode_ptr(
            Graph::zone(graph),
            initializer_list::<*mut ValueNode> {
                __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    } else if NodeTypeIsSmi(node_type, node_type_is_variant::kAllowNone) {
        // For known Smis, we can tag without a check.
        NodeBase::New_UnsafeSmiTagInt32_initializer_list_ValueNode_ptr(
            Graph::zone(graph),
            initializer_list::<*mut ValueNode> {
                __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    } else {
        NodeBase::New_Int32ToNumber_d2a2(
            Graph::zone(graph),
            initializer_list::<*mut ValueNode> {
                __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
            &mut number_conversion_mode::kCanonicalizeSmi,
        ) as *mut ValueNode
    };
    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn FromUint32ToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    let tagged: *mut ValueNode = if NodeTypeIsSmi(node_type, node_type_is_variant::kAllowNone) {
        NodeBase::New_UnsafeSmiTagUint32_initializer_list_ValueNode_ptr(
            Graph::zone(graph),
            initializer_list::<*mut ValueNode> {
                __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    } else {
        NodeBase::New_Uint32ToNumber_initializer_list_ValueNode_ptr(
            Graph::zone(graph),
            initializer_list::<*mut ValueNode> {
                __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    };
    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn FromIntPtrToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    let tagged = NodeBase::New_IntPtrToNumber_initializer_list_ValueNode_ptr(
        Graph::zone(graph),
        initializer_list::<*mut ValueNode> {
            __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
            __size_: 1,
        },
    ) as *mut ValueNode;
    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn FromFloat64ToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged = NodeBase::New_Float64ToTagged_7f3b(
        Graph::zone(graph),
        initializer_list::<*mut ValueNode> {
            __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
            __size_: 1,
        },
        &mut number_conversion_mode::kCanonicalizeSmi,
    ) as *mut ValueNode;
    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn FromHoleyFloat64ToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged = NodeBase::New_9731(
        Graph::zone(graph),
        initializer_list::<*mut ValueNode> {
            __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
            __size_: 1,
        },
        &mut number_conversion_mode::kCanonicalizeSmi,
    ) as *mut ValueNode;
    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn NonTaggedToTagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    match NodeBase::properties(&raw const (*value).base.base).value_representation() {
        value_representation::kTagged => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        value_representation::kInt32 => return FromInt32ToTagged(graph, node_type, value, predecessor),
        value_representation::kUint32 => return FromUint32ToTagged(graph, node_type, value, predecessor),
        value_representation::kIntPtr => return FromIntPtrToTagged(graph, node_type, value, predecessor),
        value_representation::kFloat64 => return FromFloat64ToTagged(graph, node_type, value, predecessor),
        value_representation::kHoleyFloat64 => return FromHoleyFloat64ToTagged(graph, node_type, value, predecessor),
        value_representation::kNone | value_representation::kRawPtr => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn EnsureTagged(
    graph: *mut Graph,
    known_node_aspects: *const KnownNodeAspects,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    if ValueNode::is_tagged(value) {
        return value;
    }
    let info = KnownNodeAspects::TryGetInfoFor(known_node_aspects, value);
    if !info.is_null() {
        let alt = NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative_const(info));
        if !alt.is_null() {
            return alt;
        }
    }
    NonTaggedToTagged(
        graph,
        if !info.is_null() { NodeInfo::type_(info) } else { node_type::kUnknown },
        value,
        predecessor,
    )
}

impl MergePointInterpreterFrameState {
    pub unsafe fn AlternativeType(
        this: *mut Self,
        alt: *const MergePointInterpreterFrameState_Alternatives,
    ) -> NodeType {
        if alt.is_null() {
            return node_type::kUnknown;
        }
        MergePointInterpreterFrameState_Alternatives::node_type(alt)
    }

    pub unsafe fn MergeValue(
        this: *mut Self,
        graph: *mut Graph,
        mut owner: Register,
        unmerged_aspects: *const KnownNodeAspects,
        merged: *mut ValueNode,
        mut unmerged: *mut ValueNode,
        per_predecessor_alternatives: *mut ThreadedListBase<MergePointInterpreterFrameState_Alternatives>,
        mut optimistic_loop_phis: bool,
    ) -> *mut ValueNode {
        // If the merged node is null, this is a pre-created loop header merge
        // frame will null values for anything that isn't a loop Phi.
        if merged.is_null() {
            // Initialise the alternatives list and cache the alternative
            // representations of the node.
            if !per_predecessor_alternatives.is_null() {
                <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::ctor(per_predecessor_alternatives);
                <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::Add_Alternatives_ptr(
                    per_predecessor_alternatives,
                    Zone::internal_New_T_102_41a51::<MergePointInterpreterFrameState_Alternatives>(
                        Graph::zone(graph),
                        MergePointInterpreterFrameState_Alternatives::new(KnownNodeAspects::TryGetInfoFor(
                            unmerged_aspects,
                            unmerged,
                        )),
                    ),
                );
            }
            return unmerged;
        }
        let UpdateLoopPhiType = MergePointInterpreterFrameState_MergeValue_Lambda {
            this_: this,
            optimistic_loop_phis: &raw mut optimistic_loop_phis,
        };
        let mut result = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*merged).base.base);
        if !result.is_null() && Phi::merge_state(result) == this {
            // It's possible that merged == unmerged at this point since loop-phis are
            // not dropped if they are only assigned to themselves in the loop.
            // Don't set inputs on exception phis.
            if Self::is_exception_handler(this) {
                // If an inlined allocation flows to an exception phi, we should consider
                // as an use.
                if NodeBase::Is::<{ NodeBase::opcode_of_InlinedAllocation }>(&raw const (*unmerged).base.base) {
                    ValueNode::add_use(unmerged);
                }
                return result as *mut ValueNode;
            }
            let unmerged_type = KnownNodeAspects::GetTypeUnchecked(unmerged_aspects, Graph::broker(graph), unmerged);
            if Phi::is_loop_phi(result) {
                MergePointInterpreterFrameState_MergeValue_Lambda::call(
                    &raw const UpdateLoopPhiType,
                    result,
                    unmerged_type,
                );
            } else {
                Phi::merge_type(result, unmerged_type);
            }
            unmerged = EnsureTagged(
                graph,
                unmerged_aspects,
                unmerged,
                *(*this).predecessors_.offset((*this).predecessors_so_far_ as isize),
            );
            NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessors_so_far_ as i32, unmerged);
            return result as *mut ValueNode;
        }
        if merged == unmerged {
            // Cache the alternative representations of the unmerged node.
            if !per_predecessor_alternatives.is_null() {
                <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::Add_Alternatives_ptr(
                    per_predecessor_alternatives,
                    Zone::internal_New_T_102_41a51::<MergePointInterpreterFrameState_Alternatives>(
                        Graph::zone(graph),
                        MergePointInterpreterFrameState_Alternatives::new(KnownNodeAspects::TryGetInfoFor(
                            unmerged_aspects,
                            unmerged,
                        )),
                    ),
                );
            }
            return merged;
        }
        // We should always statically know what the context is, so we should never
        // create Phis for it. The exception is resumable functions and OSR, where the
        // context should be statically known but we lose that static information
        // across the resume / OSR entry.
        // Up to this point all predecessors had the same value for this interpreter
        // frame slot. Now that we find a distinct value, insert a copy of the first
        // value for each predecessor seen so far, in addition to the new value.
        // TODO(verwaest): Unclear whether we want this for Maglev: Instead of
        // letting the register allocator remove phis, we could always merge through
        // the frame slot. In that case we only need the inputs for representation
        // selection, and hence could remove duplicate inputs. We'd likely need to
        // attach the interpreter register to the phi in that case?

        // For exception phis, just allocate exception handlers.
        if Self::is_exception_handler(this) {
            // ... and add an use if inputs are inlined allocation.
            if NodeBase::Is::<{ NodeBase::opcode_of_InlinedAllocation }>(&raw const (*merged).base.base) {
                ValueNode::add_use(merged);
            }
            if NodeBase::Is::<{ NodeBase::opcode_of_InlinedAllocation }>(&raw const (*unmerged).base.base) {
                ValueNode::add_use(unmerged);
            }
            return Self::NewExceptionPhi(this, Graph::zone(graph), owner);
        }
        result = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__b0367(
            Graph::zone(graph),
            (*this).predecessor_count_ as usize,
            &mut { this },
            &raw mut owner,
        );
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() {
            let mut i: u32 = 0;
            while i < (*this).predecessor_count_ {
                NodeBase::initialize_input_null(&raw mut (*result).base.base, i as i32);
                i = i.wrapping_add(1);
            }
        }
        let merged_type = ValueNode::GetStaticType(merged, Graph::broker(graph));
        let mut type_ = IntersectType(
            merged_type,
            Self::AlternativeType(
                this,
                <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::first(per_predecessor_alternatives),
            ),
        );
        let is_tagged = ValueNode::is_tagged(merged);
        let mut i: i32 = 0;
        let mut begin_1 = <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::base_begin_1acd5(
            per_predecessor_alternatives,
        );
        let end_1 = <ThreadedListBase<MergePointInterpreterFrameState_Alternatives>>::end(per_predecessor_alternatives);
        while !begin_1.op_eq(end_1) {
            let alt =
                *<ThreadedListBase_Iterator_<MergePointInterpreterFrameState_Alternatives>>::op_deref(&raw mut begin_1)
                    as *const MergePointInterpreterFrameState_Alternatives;
            let mut tagged: *mut ValueNode =
                if is_tagged { merged } else { MergePointInterpreterFrameState_Alternatives::tagged_alternative(alt) };
            if tagged.is_null() {
                tagged = NonTaggedToTagged(
                    graph,
                    MergePointInterpreterFrameState_Alternatives::node_type(alt),
                    merged,
                    *(*this).predecessors_.offset(i as isize),
                );
            }
            NodeBase::set_input(&raw mut (*result).base.base, i, tagged);
            type_ = UnionType(type_, IntersectType(merged_type, Self::AlternativeType(this, alt)));
            i = i.wrapping_add(1);
            <ThreadedListBase_Iterator_<MergePointInterpreterFrameState_Alternatives>>::base_op_inc_b0751(
                &raw mut begin_1,
            );
        }
        // Note: it's better to call GetType on {unmerged} before updating it with
        // EnsureTagged, since untagged nodes have a higher chance of having a
        // StaticType.
        let unmerged_type = KnownNodeAspects::GetTypeUnchecked(unmerged_aspects, Graph::broker(graph), unmerged);
        unmerged = EnsureTagged(
            graph,
            unmerged_aspects,
            unmerged,
            *(*this).predecessors_.offset((*this).predecessors_so_far_ as isize),
        );
        NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessors_so_far_ as i32, unmerged);
        if Phi::is_loop_phi(result) {
            MergePointInterpreterFrameState_MergeValue_Lambda::call(&raw const UpdateLoopPhiType, result, type_);
        } else {
            Phi::set_type(result, UnionType(type_, unmerged_type));
        }
        <ThreadedListBase<Phi>>::Add(&raw mut (*this).phis_, result);
        result as *mut ValueNode
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_MergeValue_Lambda {
    pub this_: *mut MergePointInterpreterFrameState,
    pub optimistic_loop_phis: *mut bool,
}

impl MergePointInterpreterFrameState_MergeValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, result: *mut Phi, unmerged_type: NodeType) {
        if (*(*this).this_).predecessors_so_far_ == 0 {
            // For loop Phis, `type` is always Unknown until the backedge has been
            // bound, so there is no point in updating it here.
            Phi::set_post_loop_type(result, unmerged_type);
            if *(*this).optimistic_loop_phis {
                // In the case of optimistic loop headers we try to speculatively use
                // the type of the incomming argument as the phi type. We verify if that
                // happened to be true before allowing the loop to conclude in
                // `TryMergeLoop`. Some types which are known to cause issues are
                // generalized here.
                let mut initial_optimistic_type = unmerged_type;
                if !IsEmptyNodeType(IntersectType(unmerged_type, node_type::kString)) {
                    // Make sure we don't depend on something being an internalized string
                    // in particular, by making the type cover all String subtypes.
                    initial_optimistic_type = UnionType(unmerged_type, node_type::kString);
                }
                Phi::set_type(result, initial_optimistic_type);
            }
        } else {
            if *(*this).optimistic_loop_phis {
                let node_info = KnownNodeAspects::TryGetMutableInfoFor(
                    (*(*this).this_).known_node_aspects_.op_arrow(),
                    result as *mut ValueNode,
                );
                if !node_info.is_null() {
                    NodeInfo::UnionType(node_info, unmerged_type);
                }
                Phi::merge_type(result, unmerged_type);
            }
            Phi::merge_post_loop_type(result, unmerged_type);
        }
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn MergeLoopValue(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        owner: Register,
        unmerged_aspects: *const KnownNodeAspects,
        merged: *mut ValueNode,
        mut unmerged: *mut ValueNode,
    ) {
        let result = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*merged).base.base);
        if result.is_null() || Phi::merge_state(result) != this {
            // Not a loop phi, we don't have to do anything.
            return;
        }
        let unmerged_type = KnownNodeAspects::GetTypeUnchecked(unmerged_aspects, Graph::broker(graph), unmerged);
        unmerged = EnsureTagged(
            graph,
            unmerged_aspects,
            unmerged,
            *(*this).predecessors_.offset((*this).predecessors_so_far_ as isize),
        );
        NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessor_count_.wrapping_sub(1) as i32, unmerged);
        Phi::merge_post_loop_type(result, unmerged_type);
        // We've just merged the backedge, which means that future uses of this Phi
        // will be after the loop, so we can now promote `post_loop_type` to the
        // regular `type`.
        Phi::promote_post_loop_type(result);
        let unmerged_phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*unmerged).base.base);
        if !unmerged_phi.is_null() {
            // Propagating the `use_repr` from {result} to {unmerged_phi}.
            Phi::RecordUseReprHint(unmerged_phi, Phi::use_repr_hints(result), false);
        } else {
            let call = NodeBase::TryCast::<CallKnownJSFunction, { NodeBase::opcode_of_CallKnownJSFunction }>(
                &raw mut (*unmerged).base.base,
            );
            if !call.is_null() {
                CallKnownJSFunction::RecordUseReprHint(call, Phi::use_repr_hints(result));
            }
        }
    }

    pub unsafe fn NewLoopPhi(this: *mut Self, zone: *mut Zone, mut reg: Register) -> *mut ValueNode {
        // Create a new loop phi, which for now is empty.
        let result = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__b0367(
            zone,
            (*this).predecessor_count_ as usize,
            &mut { this },
            &raw mut reg,
        );
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() {
            let mut i: u32 = 0;
            while i < (*this).predecessor_count_ {
                NodeBase::initialize_input_null(&raw mut (*result).base.base, i as i32);
                i = i.wrapping_add(1);
            }
        }
        <ThreadedListBase<Phi>>::Add(&raw mut (*this).phis_, result);
        result as *mut ValueNode
    }

    pub unsafe fn ReducePhiPredecessorCount(this: *mut Self, num: u32) {
        let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(&raw mut (*this).phis_);
        let end_1 = <ThreadedListBase<Phi>>::end(&raw mut (*this).phis_);
        while !begin_1.op_eq(end_1) {
            let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
            NodeBase::reduce_input_count(&raw mut (*phi).base.base, num as i32);
            if (*this).predecessors_so_far_ == (*this).predecessor_count_.wrapping_sub(1)
                && (*this).predecessor_count_ > 1
                && Phi::is_loop_phi(phi)
            {
                Phi::promote_post_loop_type(phi);
            }
            <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
        }
    }

    pub unsafe fn IsUnreachableByForwardEdge(this: *const Self) -> bool {
        match (*this).predecessor_count_ {
            0 => {
                // This happens after the back-edge of a resumable loop died at which
                // point we mark it non-looping.
                true
            }
            1 => Self::is_loop(this),
            _ => false,
        }
    }

    pub unsafe fn IsUnreachable(this: *const Self) -> bool {
        if Self::is_exception_handler(this) {
            return false;
        }
        if Self::is_resumable_loop(this) {
            return false;
        }
        Self::IsUnreachableByForwardEdge(this)
    }

    pub unsafe fn RemovePredecessorAt(this: *mut Self, predecessor_id: i32) {
        // Only call this function if we have already process all merge points.
        // Shift predecessors_ by 1.
        let mut i = predecessor_id as u32;
        while i < (*this).predecessor_count_.wrapping_sub(1) {
            *(*this).predecessors_.offset(i as isize) = *(*this).predecessors_.offset(i.wrapping_add(1) as isize);
            // Update cache in unconditional control node.
            let control = BasicBlock::control_node(*(*this).predecessors_.offset(i as isize));
            let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
            if !unconditional_control.is_null() {
                UnconditionalControlNode::set_predecessor_id(unconditional_control, i as i32);
            }
            i = i.wrapping_add(1);
        }
        // Remove Phi input of index predecessor_id.
        let range_1 = Self::phis(this);
        let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(range_1);
        let end_1 = <ThreadedListBase<Phi>>::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
            if !NodeBase::input(&raw mut (*phi).base.base, predecessor_id).node().is_null() {
                Input::clear(&mut NodeBase::input(&raw mut (*phi).base.base, predecessor_id));
            }
            // Shift phi inputs by 1.
            let mut i = predecessor_id;
            while i < NodeBase::input_count(&raw const (*phi).base.base).wrapping_sub(1) {
                // Do not call change_input, since we don't want to update the use count.
                NodeBase::move_input(&raw mut (*phi).base.base, i, i.wrapping_add(1));
                i = i.wrapping_add(1);
            }
            NodeBase::reduce_input_count(&raw mut (*phi).base.base, 1);
            <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
        }
        (*this).predecessor_count_ = (*this).predecessor_count_.wrapping_sub(1);
        (*this).predecessors_so_far_ = (*this).predecessors_so_far_.wrapping_sub(1);
    }

    pub unsafe fn PrintVirtualObjects(
        this: *mut Self,
        info: *const MaglevCompilationInfo,
        from_ifs: VirtualObjectList,
    ) {
        if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t_2, Tracer);
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    Tracer::ctor_MaglevCompilationInfo_ptr(t_2.p(), info);
                    t_2.live()
                });
                TraceLogger::op_shl_TraceVirtualObjects_ref(
                    TraceLogger::op_shl_i8_array_ref::<16>(
                        TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                        c"  - VOs (IFS): ".as_ptr() as *const [i8; 16],
                    ),
                    &{
                        let mut v_3 = rt::room!(TraceVirtualObjects);
                        v_3.virtual_objects = &raw const from_ifs;
                        v_3
                    },
                );
            }
        }
        if (*this).known_node_aspects_.to_bool() {
            if (*v8_flags.p()).trace_maglev_graph_building.to_bool() && MaglevCompilationInfo::is_tracing_enabled(info)
            {
                {
                    rt::temp!(t_5, Tracer);
                    rt::temp!(t_4, TraceLogger);
                    TraceLogger::ctor(t_4.p(), {
                        Tracer::ctor_MaglevCompilationInfo_ptr(t_5.p(), info);
                        t_5.live()
                    });
                    TraceLogger::op_shl_TraceVirtualObjects_ref(
                        TraceLogger::op_shl_i8_array_ref::<18>(
                            TraceLogger::op_shl_TraceColor(t_4.live(), trace_color::kInfo),
                            c"  - VOs (merge): ".as_ptr() as *const [i8; 18],
                        ),
                        &{
                            let mut v_6 = rt::room!(TraceVirtualObjects);
                            v_6.virtual_objects =
                                KnownNodeAspects::virtual_objects((*this).known_node_aspects_.op_arrow());
                            v_6
                        },
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterFrameState {
    pub frame_: RegisterFrameArray<*mut ValueNode>,
    pub known_node_aspects_: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
}

impl InterpreterFrameState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_dtor_4000d(
            &raw mut (*this).known_node_aspects_,
        );
    }

    #[inline]
    pub unsafe fn new(
        info: *const MaglevCompilationUnit,
        mut known_node_aspects: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    ) -> Self {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        let mut this = Self {
            frame_: RegisterFrameArray::<*mut ValueNode>::maglev_new_MaglevCompilationUnit_ref_a4e79(info),
            known_node_aspects_: __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(
                &raw mut known_node_aspects,
            ),
        };
        *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut this.frame_, Register::virtual_accumulator()) =
            std::ptr::null_mut::<ValueNode>();
        this
    }

    #[inline]
    pub unsafe fn set_accumulator(this: *mut Self, value: *mut ValueNode) {
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut (*this).frame_, Register::virtual_accumulator()) =
            ValueNode::Unwrap(value);
    }

    #[inline]
    pub unsafe fn accumulator(self) -> *mut ValueNode { *self.frame_.op_index_const(Register::virtual_accumulator()) }

    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register, value: *mut ValueNode) {
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *RegisterFrameArray::<*mut ValueNode>::op_index(&raw mut (*this).frame_, reg) = ValueNode::Unwrap(value);
    }

    #[inline]
    pub unsafe fn get(self, reg: Register) -> *mut ValueNode { *self.frame_.op_index_const(reg) }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects { (*this).known_node_aspects_.get() }

    #[inline]
    pub unsafe fn known_node_aspects_const(self) -> *const KnownNodeAspects { self.known_node_aspects_.get() }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        this: *mut Self,
        mut known_node_aspects: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &raw mut known_node_aspects);
    }

    #[inline]
    pub unsafe fn TakeKnownNodeAspects(
        this: *mut Self,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(&raw mut (*this).known_node_aspects_)
    }

    #[inline]
    pub unsafe fn virtual_objects(self) -> *const VirtualObjectList {
        KnownNodeAspects::virtual_objects(self.known_node_aspects_.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactInterpreterFrameState {
    pub live_registers_and_accumulator_: *mut *mut ValueNode,
    pub liveness_: *const BytecodeLivenessState,
}

impl CompactInterpreterFrameState {
    #[inline]
    pub unsafe fn new(info: *const MaglevCompilationUnit, liveness: *const BytecodeLivenessState) -> Self {
        Self {
            live_registers_and_accumulator_: Zone::AllocateArray::<*mut ValueNode>(
                MaglevCompilationUnit::zone(info),
                Self::SizeFor(info, liveness),
            ),
            liveness_: liveness,
        }
    }

    #[inline]
    pub unsafe fn new_InterpreterFrameState_ref(
        info: *const MaglevCompilationUnit,
        liveness: *const BytecodeLivenessState,
        state: *const InterpreterFrameState,
    ) -> Self {
        let mut this = Self::new(info, liveness);
        Self::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_1cb92(
            &raw mut this,
            info,
            &mut CompactInterpreterFrameState_new_Lambda { state },
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactInterpreterFrameState_new_Lambda {
    pub state: *const InterpreterFrameState,
}

impl CompactInterpreterFrameState_new_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = (*(*this).state).get(reg);
    }
}

impl CompactInterpreterFrameState {
    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_cead9<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut GraphBuildingNodeProcessor_BuildFrameState_Lambda_6278<T>,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            GraphBuildingNodeProcessor_BuildFrameState_Lambda_6278::<T>::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_9210d<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ea571(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_27931<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_a45c1(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_4d76f<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c117b(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_6b235<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_f1cfb(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_807df<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_620cf(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_b4ed7<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ba69d(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_b07c3<T: Copy, U: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut U>,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut U>::maglev_call_ValueNode_ptr_ref_Register_const_1fa8b(f, (*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_33483<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>::maglev_call_ValueNode_ptr_ref_Register_const_29569(f, (*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_904dd<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>::maglev_call_ValueNode_ptr_ref_Register_const_c0645(f, (*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_f5daf<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintExceptionHandlerPoint_Lambda<T>,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            PrintExceptionHandlerPoint_Lambda::<T>::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_f069b<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut GraphBuildingNodeProcessor_BuildFrameState_Lambda_6295<T>,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            GraphBuildingNodeProcessor_BuildFrameState_Lambda_6295::<T>::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_af5a3<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ea571(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_4b019<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_a45c1(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_3cc39<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c117b(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_f0ced<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_f1cfb(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_6e453<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_620cf(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_4f685<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ba69d(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_2b789<T: Copy, U: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut U>,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut U>::maglev_call_ValueNode_ptr_ref_Register_const_1fa8b(f, (*this).live_registers_and_accumulator_.offset((MaglevCompilationUnit::parameter_count(info) as i32).wrapping_add(Self::context_register_count_).wrapping_add(live_reg) as isize), reg);
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_75c3f<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>::maglev_call_ValueNode_ptr_ref_Register_const_29569(f, (*this).live_registers_and_accumulator_.offset((MaglevCompilationUnit::parameter_count(info) as i32).wrapping_add(Self::context_register_count_).wrapping_add(live_reg) as isize), reg);
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_d9be7<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>::maglev_call_ValueNode_ptr_ref_Register_const_c0645(f, (*this).live_registers_and_accumulator_.offset((MaglevCompilationUnit::parameter_count(info) as i32).wrapping_add(Self::context_register_count_).wrapping_add(live_reg) as isize), reg);
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_84f6f<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintExceptionHandlerPoint_Lambda<T>,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            PrintExceptionHandlerPoint_Lambda::<T>::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_1f807<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_9210d::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_ea571(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_af5a3::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_db9c1<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_27931::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_a45c1(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_4b019::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_95365<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_4d76f::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_c117b(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_3cc39::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_f7e37<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_6b235::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_f1cfb(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_f0ced::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_311e3<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_807df::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_620cf(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_6e453::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_d6b37<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_b4ed7::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
        >::maglev_call_ValueNode_ptr_ref_Register_const_ba69d(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_4f685::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_6b0f7<T: Copy, U: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut U>,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_b07c3::<T, U>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut U>::maglev_call_ValueNode_ptr_ref_Register_const_1fa8b(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_2b789::<T, U>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_2c073<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        >,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_33483::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>::maglev_call_ValueNode_ptr_ref_Register_const_29569(f, Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_75c3f::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_1240d<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_904dd::<T>(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>::maglev_call_ValueNode_ptr_ref_Register_const_c0645(f, Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_d9be7::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_36ee9<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintExceptionHandlerPoint_Lambda<T>,
    ) {
        Self::maglev_ForEachParameter_MaglevCompilationUnit_ref_Lambda_ref_const_129_f5daf::<T>(this, info, f);
        PrintExceptionHandlerPoint_Lambda::<T>::call(f, *Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_MaglevCompilationUnit_ref_Lambda_ref_const_145_84f6f::<T>(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_fd7df<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_1f807::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ea571(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_6cbf9<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_db9c1::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_a45c1(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_0c091<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_95365::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c117b(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_ae39d<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_f7e37::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_f1cfb(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_d2abb<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_311e3::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_620cf(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_584cb<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_d6b37::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                T,
                *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<T>,
            >::maglev_call_ValueNode_ptr_ref_Register_const_ba69d(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_ba125<T: Copy, U: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut U>,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_6b0f7::<T, U>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut U>::maglev_call_ValueNode_ptr_ref_Register_const_1fa8b(f, Self::accumulator_const(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_e8693<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            T,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        >,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_2c073::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>::maglev_call_ValueNode_ptr_ref_Register_const_29569(f, Self::accumulator_const(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_3128f<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_1240d::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<T, *mut RewireDeoptFramePhiRefs_Lambda<T>>::maglev_call_ValueNode_ptr_ref_Register_const_c0645(f, Self::accumulator_const(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_35e25<T: Copy>(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintExceptionHandlerPoint_Lambda<T>,
    ) {
        Self::maglev_ForEachRegister_MaglevCompilationUnit_ref_Lambda_ref_const_174_36ee9::<T>(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            PrintExceptionHandlerPoint_Lambda::<T>::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_129_7e7e2(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1694,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1694::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_b4ded(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_94bf1(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_7e0d5(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_0ca03(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_3de52(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c30b0(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_229fb(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
            >::maglev_call_ValueNode_ptr_ref_Register_const_79b62(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_9b3b9(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
            >::maglev_call_ValueNode_ptr_ref_Register_const_63f78(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_71d72(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_28888(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_75183(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_8c2e6(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_460,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            PrintSingleDeoptFrame_Lambda_460::call(f, *(*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_c8a06(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_471,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            PrintSingleDeoptFrame_Lambda_471::call(f, *(*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_129_2de02(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_7fce9(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut InterpreterFrameState_CopyFrom_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            InterpreterFrameState_CopyFrom_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_37647(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut UpdateInterpretedFrame_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            UpdateInterpretedFrame_Lambda::call(f, (*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_cebec(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_137_f317b(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForLoop_Lambda_158,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_NewForLoop_Lambda_158::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_49f16(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForPeel_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_NewForPeel_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_7d746(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForCatchBlock_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_NewForCatchBlock_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_92c1e(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergePhis_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_MergePhis_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_d4d68(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_MergeLoop_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            LoopMergePointInterpreterFrameState_MergeLoop_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_1e205(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_7e214(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_137_29ade(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergeThrow_Lambda_529,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_MergeThrow_Lambda_529::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_09730(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_New_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            MergePointInterpreterFrameState_New_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_1bfb6(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CompactInterpreterFrameState_new_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            CompactInterpreterFrameState_new_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_0abe3(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneDeoptFrame_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            CloneDeoptFrame_Lambda::call(f, (*this).live_registers_and_accumulator_.offset(i as isize), reg);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_23c5d(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneCompactInterpreterFrameState_Lambda,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::FromParameterIndex(i);
            CloneCompactInterpreterFrameState_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(i as isize),
                reg,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_145_5c42e(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1709,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MaglevFrameTranslationBuilder_BuildDeoptFrameValues_Lambda_1709::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_97c02(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_94bf1(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_36238(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_0ca03(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_94066(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c30b0(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_e5450(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
            >::maglev_call_ValueNode_ptr_ref_Register_const_79b62(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_94e92(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
            >::maglev_call_ValueNode_ptr_ref_Register_const_63f78(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_f8145(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_fbaa7(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_70678(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_8756a(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_460,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            PrintSingleDeoptFrame_Lambda_460::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_e19bc(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_471,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            PrintSingleDeoptFrame_Lambda_471::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_145_ca048(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_67af7(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut InterpreterFrameState_CopyFrom_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            InterpreterFrameState_CopyFrom_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_8d9e8(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut UpdateInterpretedFrame_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            UpdateInterpretedFrame_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_41472(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_156_0c8a2(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForLoop_Lambda_183,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_NewForLoop_Lambda_183::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_834d9(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForPeel_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_NewForPeel_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_6dacd(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForCatchBlock_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_NewForCatchBlock_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_01dc6(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergePhis_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_MergePhis_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_d6b9d(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_MergeLoop_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            LoopMergePointInterpreterFrameState_MergeLoop_Lambda::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_25bda(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_49638(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494::call(
                f,
                *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_156_1bc83(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergeThrow_Lambda_537,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_MergeThrow_Lambda_537::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_fe9c6(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_New_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            MergePointInterpreterFrameState_New_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_99217(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CompactInterpreterFrameState_new_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            CompactInterpreterFrameState_new_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_f80ea(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneDeoptFrame_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            CloneDeoptFrame_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_c7596(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneCompactInterpreterFrameState_Lambda,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            let reg = Register::new(register_index);
            CloneCompactInterpreterFrameState_Lambda::call(
                f,
                (*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_f5b59(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForPeel_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_49f16(this, info, f);
        MergePointInterpreterFrameState_NewForPeel_Lambda::call(
            f,
            Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_834d9(this, info, f);
    }

    #[inline]
    pub unsafe fn ForEachRegister_Lambda(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForCatchBlock_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_7d746(this, info, f);
        MergePointInterpreterFrameState_NewForCatchBlock_Lambda::call(
            f,
            Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_6dacd(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_c4214(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergePhis_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_92c1e(this, info, f);
        MergePointInterpreterFrameState_MergePhis_Lambda::call(
            f,
            Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_01dc6(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_b7fe6(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_MergeLoop_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_d4d68(this, info, f);
        LoopMergePointInterpreterFrameState_MergeLoop_Lambda::call(
            f,
            *Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_d6b9d(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_24af3(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_1e205(this, info, f);
        LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455::call(
            f,
            *Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_25bda(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_8aae7(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_7e214(this, info, f);
        LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494::call(
            f,
            *Self::context(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_49638(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_5497f(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_New_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_09730(this, info, f);
        MergePointInterpreterFrameState_New_Lambda::call(f, Self::context(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_fe9c6(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_8ffa3(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CompactInterpreterFrameState_new_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_1bfb6(this, info, f);
        CompactInterpreterFrameState_new_Lambda::call(f, Self::context(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_99217(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_fb8d9(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneDeoptFrame_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_0abe3(this, info, f);
        CloneDeoptFrame_Lambda::call(f, Self::context(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_f80ea(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_f1ff1(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneCompactInterpreterFrameState_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_137_23c5d(this, info, f);
        CloneCompactInterpreterFrameState_Lambda::call(f, Self::context(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_156_c7596(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_fc388(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_b4ded(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >::maglev_call_ValueNode_ptr_ref_Register_const_94bf1(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_97c02(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_3181d(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_7e0d5(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >::maglev_call_ValueNode_ptr_ref_Register_const_0ca03(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_36238(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_a9385(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_3de52(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >::maglev_call_ValueNode_ptr_ref_Register_const_c30b0(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_94066(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_96eca(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_229fb(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >::maglev_call_ValueNode_ptr_ref_Register_const_79b62(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_e5450(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_b6550(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_9b3b9(this, info, f);
        DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >::maglev_call_ValueNode_ptr_ref_Register_const_63f78(
            f,
            Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_94e92(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_4857c(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_71d72(this, info, f);
        MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda::call(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_f8145(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_e5d73(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_28888(this, info, f);
        MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda::call(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_fbaa7(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_f6850(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_75183(this, info, f);
        MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda::call(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_70678(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_88f92(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_460,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_8c2e6(this, info, f);
        PrintSingleDeoptFrame_Lambda_460::call(f, *Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_8756a(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_83984(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_471,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_c8a06(this, info, f);
        PrintSingleDeoptFrame_Lambda_471::call(f, *Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_e19bc(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_5e187(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut InterpreterFrameState_CopyFrom_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_7fce9(this, info, f);
        InterpreterFrameState_CopyFrom_Lambda::call(f, *Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_67af7(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_cf663(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut UpdateInterpretedFrame_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_37647(this, info, f);
        UpdateInterpretedFrame_Lambda::call(f, Self::context_const(this, info), Register::current_context());
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_8d9e8(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_3b737(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda,
    ) {
        Self::maglev_ForEachParameter_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_129_cebec(this, info, f);
        CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda::call(
            f,
            *Self::context_const(this, info),
            Register::current_context(),
        );
        Self::maglev_ForEachLocal_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_145_41472(this, info, f);
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_daf11(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_NewForPeel_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_f5b59(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MergePointInterpreterFrameState_NewForPeel_Lambda::call(
                f,
                Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_10062(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_MergePhis_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_c4214(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MergePointInterpreterFrameState_MergePhis_Lambda::call(
                f,
                Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_88ec1(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_MergeLoop_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_b7fe6(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            LoopMergePointInterpreterFrameState_MergeLoop_Lambda::call(
                f,
                *Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_c3e7e(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_24af3(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_455::call(
                f,
                *Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_4fc63(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_8aae7(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            LoopMergePointInterpreterFrameState_TryMergeLoop_Lambda_494::call(
                f,
                *Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_f0071(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut MergePointInterpreterFrameState_New_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_5497f(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MergePointInterpreterFrameState_New_Lambda::call(
                f,
                Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_1cb92(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CompactInterpreterFrameState_new_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_8ffa3(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            CompactInterpreterFrameState_new_Lambda::call(
                f,
                Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_6f62c(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneDeoptFrame_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_fb8d9(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            CloneDeoptFrame_Lambda::call(f, Self::accumulator(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_603c5(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: *mut CloneCompactInterpreterFrameState_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_167_f1ff1(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            CloneCompactInterpreterFrameState_Lambda::call(
                f,
                Self::accumulator(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_8ba2d(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_fc388(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            let p_1 = Self::accumulator_const(this, info);
            let a_2 = Register::virtual_accumulator();
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_94bf1(f, *p_1, a_2);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_35a26(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_3181d(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            let p_1 = Self::accumulator_const(this, info);
            let a_2 = Register::virtual_accumulator();
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
            >::maglev_call_ValueNode_ptr_ref_Register_const_0ca03(f, *p_1, a_2);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_b927b(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_a9385(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                LazyDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
            >::maglev_call_ValueNode_ptr_ref_Register_const_c30b0(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_9cdb2(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_96eca(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
            >::maglev_call_ValueNode_ptr_ref_Register_const_79b62(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_ebc93(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_b6550(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                EagerDeoptInfo,
                *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
            >::maglev_call_ValueNode_ptr_ref_Register_const_63f78(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_b67a3(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_4857c(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MaglevGraphBuilder_GetLatestCheckpointedFrame_Lambda::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_6424e(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_e5d73(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MaglevGraphBuilder_GetDeoptFrameForLazyDeoptHelper_Lambda::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_62567(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_f6850(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            MaglevGraphBuilder_GetDeoptFrameForEntryStackCheck_Lambda::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_48282(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_460,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_88f92(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            PrintSingleDeoptFrame_Lambda_460::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_3b7bf(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut PrintSingleDeoptFrame_Lambda_471,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_83984(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            PrintSingleDeoptFrame_Lambda_471::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_dca2f(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut InterpreterFrameState_CopyFrom_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_5e187(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            InterpreterFrameState_CopyFrom_Lambda::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_d4a08(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut UpdateInterpretedFrame_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_cf663(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            UpdateInterpretedFrame_Lambda::call(
                f,
                Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_2b7f1(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: *mut CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda,
    ) {
        Self::maglev_ForEachRegister_Lambda_ref_MaglevCompilationUnit_ref_Lambda_ref_const_174_3b737(this, info, f);
        if BytecodeLivenessState::AccumulatorIsLive((*this).liveness_) {
            CandidateAnalyzer_MarkFrameStateReceiverAndFunctionAsEscaping_Lambda::call(
                f,
                *Self::accumulator_const(this, info),
                Register::virtual_accumulator(),
            );
        }
    }

    #[inline]
    pub unsafe fn liveness(this: *const Self) -> *const BytecodeLivenessState { (*this).liveness_ }

    #[inline]
    pub unsafe fn accumulator(this: *mut Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator_.add(Self::size(this, info).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn accumulator_const(this: *const Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator_.add(Self::size(this, info).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn context(this: *mut Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator_.offset(MaglevCompilationUnit::parameter_count(info) as isize)
    }

    #[inline]
    pub unsafe fn context_const(this: *const Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator_.offset(MaglevCompilationUnit::parameter_count(info) as isize)
    }

    #[inline]
    pub unsafe fn GetValueOf(this: *const Self, reg: Register, info: *const MaglevCompilationUnit) -> *mut ValueNode {
        if reg.op_eq(Register::current_context()) {
            return *Self::context_const(this, info);
        }
        if reg.op_eq(Register::virtual_accumulator()) {
            return *Self::accumulator_const(this, info);
        }
        if reg.is_parameter() {
            return *(*this).live_registers_and_accumulator_.offset(reg.ToParameterIndex() as isize);
        }
        let mut live_reg: i32 = 0;
        // TODO(victorgomes): See if we can do better than a linear search here.
        let mut begin_1 = BytecodeLivenessState::begin((*this).liveness_);
        let end_1 = BytecodeLivenessState::end((*this).liveness_);
        while BytecodeLivenessState_Iterator_::op_ne(&raw const begin_1, &raw const end_1) {
            let register_index = BytecodeLivenessState_Iterator_::op_deref(&raw const begin_1);
            if reg.op_eq(Register::new(register_index)) {
                return *(*this).live_registers_and_accumulator_.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32)
                        .wrapping_add(Self::context_register_count_)
                        .wrapping_add(live_reg) as isize,
                );
            }
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessState_Iterator_::op_inc(&raw mut begin_1);
        }
        // No value in this frame state.
        std::ptr::null_mut::<ValueNode>()
    }

    #[inline]
    pub unsafe fn size(this: *const Self, info: *const MaglevCompilationUnit) -> usize {
        Self::SizeFor(info, (*this).liveness_)
    }

    #[inline]
    pub unsafe fn SizeFor(info: *const MaglevCompilationUnit, liveness: *const BytecodeLivenessState) -> usize {
        (MaglevCompilationUnit::parameter_count(info) as i32)
            .wrapping_add(Self::context_register_count_)
            .wrapping_add(BytecodeLivenessState::live_value_count(liveness)) as usize
    }

    /// TODO(leszeks): Only include the context register if there are any
    /// Push/PopContext calls.
    pub const context_register_count_: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointRegisterState {
    pub values_: [RegisterState; kAllocatableGeneralRegisterCount as usize],
    pub double_values_: [RegisterState; kAllocatableDoubleRegisterCount as usize],
}

impl MergePointRegisterState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).values_ = [
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
        ];
        (*this).double_values_ = [
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
        ];
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_40e39(
        this: *mut Self,
        f: *mut BasicBlock_HasPhisOrRegisterMerges_Lambda_377,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            BasicBlock_HasPhisOrRegisterMerges_Lambda_377::call(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_ee89b(
        this: *mut Self,
        f: *mut MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1048,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1048::call(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn ForEachGeneralRegister_Lambda_ref(this: *mut Self, f: *mut MaglevPrintingVisitor_Process_Lambda) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            MaglevPrintingVisitor_Process_Lambda::call_Register(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_4ecd0(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110<
            *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110::<
                *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
            >::maglev_call_Register_RegisterState_ref_const_8be71(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_12afb(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110<
            *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110::<
                *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
            >::maglev_call_Register_RegisterState_ref_const_d830b(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_5133e(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110<
            *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110::<
                *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
            >::maglev_call_Register_RegisterState_ref_const_62a0c(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_5be8b(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110<
            *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).values_[0];
        let range_1 = MaglevAssembler::GetAllocatableRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::op_ne(&raw mut begin_1, end_1)
        {
            let reg =
                RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_deref_024c1(
                    &raw mut begin_1,
                );
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2110::<
                *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
            >::maglev_call_Register_RegisterState_ref_const_18b99(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<crate::src::codegen::x64::register_x64::Register>::internal_op_inc_39d95(
                &raw mut begin_1,
            );
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_1213b(
        this: *mut Self,
        f: *mut BasicBlock_HasPhisOrRegisterMerges_Lambda_385,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            BasicBlock_HasPhisOrRegisterMerges_Lambda_385::call(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_018c1(
        this: *mut Self,
        f: *mut MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1072,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            MaglevCodeGeneratingNodeProcessor_EmitBlockEndGapMoves_Lambda_1072::call(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ForEachDoubleRegister_Lambda_ref(this: *mut Self, f: *mut MaglevPrintingVisitor_Process_Lambda) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            MaglevPrintingVisitor_Process_Lambda::call_XMMRegister(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_6459c(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114<
            *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114::<
                *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
            >::maglev_call_XMMRegister_RegisterState_ref_const_0d8dd(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_d721d(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114<
            *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114::<
                *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
            >::maglev_call_XMMRegister_RegisterState_ref_const_95612(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_b0ea4(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114<
            *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114::<
                *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
            >::maglev_call_XMMRegister_RegisterState_ref_const_7c7c8(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_92b0e(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114<
            *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
        >,
    ) {
        let mut current_value = &raw mut (*this).double_values_[0];
        let range_1 = MaglevAssembler::GetAllocatableDoubleRegisters();
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_1);
            StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_2114::<
                *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
            >::maglev_call_XMMRegister_RegisterState_ref_const_27613(f, reg, current_value);
            current_value = current_value.add(1);
            RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState {
    pub unit_: *const MaglevCompilationUnit,
    pub predecessor_count_: u32,
    pub predecessors_so_far_: u32,
    pub bitfield_: u32,
    pub merge_offset_: i32,
    pub predecessors_: *mut *mut BasicBlock,
    pub phis_: ThreadedListBase<Phi>,
    pub frame_state_: CompactInterpreterFrameState,
    pub known_node_aspects_: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    pub context_scope_info_: ContextScopeInfo,
    /// {pre_predecessor_alternatives_} is used to keep track of the alternatives
    /// of Phi inputs. Once the block has been merged, it's not used anymore.
    pub per_predecessor_alternatives_: *mut ThreadedListBase<MergePointInterpreterFrameState_Alternatives>,
    /// Set by the register allocator, which only publishes it here once it is
    /// fully initialized. Never set when the Maglev graph is only used as
    /// Turbolev's frontend.
    pub register_state_: *mut MergePointRegisterState,
}

impl MergePointInterpreterFrameState {
    /// For catch blocks, store the interpreter register holding the context.
    /// This will be the same value for all incoming merges.
    #[inline(always)]
    pub unsafe fn catch_block_context_register_(&self) -> *mut Register {
        (&raw const *self as *mut u8).add(88) as *mut Register
    }
}

pub type MergePointInterpreterFrameState_BasicBlockType = i32;
pub mod merge_point_interpreter_frame_state_basic_block_type {
    pub const kDefault: i32 = 0;
    pub const kLoopHeader: i32 = 1;
    pub const kExceptionHandlerStart: i32 = 2;
    pub const kUnusedExceptionHandlerStart: i32 = 3;
}

impl MergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn context_scope_info(this: *const Self) -> ContextScopeInfo { (*this).context_scope_info_ }

    #[inline]
    pub unsafe fn has_context_scope_info(this: *const Self) -> bool { (*this).context_scope_info_.has_value() }

    /// Merges a dead framestate (e.g. one which has been early terminated with a
    /// deopt).
    #[inline]
    pub unsafe fn MergeDead(this: *mut Self, compilation_unit: *const MaglevCompilationUnit, num: u32) {
        Self::ReducePhiPredecessorCount(this, num);
        (*this).predecessor_count_ = (*this).predecessor_count_.wrapping_sub(num);
    }

    /// Merges a dead loop framestate (e.g. one where the block containing the
    /// JumpLoop has been early terminated with a deopt).
    #[inline]
    pub unsafe fn MergeDeadLoop(this: *mut Self, compilation_unit: *const MaglevCompilationUnit) {
        // This should be the last predecessor we try to merge.
        Self::MergeDead(this, compilation_unit, 1);
        // This means that this is no longer a loop.
        Self::clear_is_loop(this);
    }

    /// Clears dead loop state, after all merges have already be done.
    #[inline]
    pub unsafe fn TurnLoopIntoRegularBlock(this: *mut Self) {
        (*this).predecessor_count_ = (*this).predecessor_count_.wrapping_sub(1);
        (*this).predecessors_so_far_ = (*this).predecessors_so_far_.wrapping_sub(1);
        Self::ReducePhiPredecessorCount(this, 1);
        Self::clear_is_loop(this);
    }

    /// Returns and clears the known node aspects on this state. Expects to only
    /// ever be called once, when starting a basic block with this state.
    #[inline]
    pub unsafe fn TakeKnownNodeAspects(
        this: *mut Self,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(&raw mut (*this).known_node_aspects_)
    }

    #[inline]
    pub unsafe fn CloneKnownNodeAspects(
        this: *mut Self,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        KnownNodeAspects::Clone_((*this).known_node_aspects_.op_arrow())
    }

    #[inline]
    pub unsafe fn ClearKnownNodeAspects(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::reset_KnownNodeAspects_ptr(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<KnownNodeAspects>(),
        );
    }

    #[inline]
    pub unsafe fn MergeNodeAspects(this: *mut Self, zone: *mut Zone, known_node_aspects: *const KnownNodeAspects) {
        if !(*this).known_node_aspects_.to_bool() {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::Clone_(known_node_aspects)).0);
        } else {
            KnownNodeAspects::Merge((*this).known_node_aspects_.op_arrow(), known_node_aspects, zone);
        }
    }

    #[inline]
    pub unsafe fn MergeNodeAspects_unique_ptr_KnownNodeAspects_Deleter(
        this: *mut Self,
        zone: *mut Zone,
        mut known_node_aspects: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        if !(*this).known_node_aspects_.to_bool() {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &raw mut known_node_aspects);
        } else {
            KnownNodeAspects::Merge((*this).known_node_aspects_.op_arrow(), known_node_aspects.op_deref(), zone);
        }
    }

    #[inline]
    pub unsafe fn frame_state(this: *const Self) -> *const CompactInterpreterFrameState {
        &raw const (*this).frame_state_
    }

    #[inline]
    pub unsafe fn has_register_state(this: *const Self) -> bool { !(*this).register_state_.is_null() }

    #[inline]
    pub unsafe fn register_state(this: *mut Self) -> *mut MergePointRegisterState { (*this).register_state_ }

    #[inline]
    pub unsafe fn set_register_state(this: *mut Self, register_state: *mut MergePointRegisterState) {
        (*this).register_state_ = register_state;
    }

    #[inline]
    pub unsafe fn has_phi(this: *const Self) -> bool { !<ThreadedListBase<Phi>>::is_empty(&raw const (*this).phis_) }

    #[inline]
    pub unsafe fn phis(this: *mut Self) -> *mut ThreadedListBase<Phi> { &raw mut (*this).phis_ }

    /// Takes ownership of the phis of {from}, reparenting them to this merge
    /// state so that Phi::merge_state() stays consistent with the block they now
    /// belong to. {from}'s phi list is left empty.
    #[inline]
    pub unsafe fn TakePhisFrom(this: *mut Self, from: *mut Self) {
        let range_1 = Self::phis(from);
        let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(range_1);
        let end_1 = <ThreadedListBase<Phi>>::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
            (*phi).merge_state_ = this;
            <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
        }
        <ThreadedListBase<Phi>>::Append(&raw mut (*this).phis_, Self::phis(from));
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> u32 { (*this).predecessor_count_ }

    #[inline]
    pub unsafe fn predecessors_so_far(this: *const Self) -> u32 { (*this).predecessors_so_far_ }

    #[inline]
    pub unsafe fn predecessor_at(this: *const Self, i: i32) -> *mut BasicBlock {
        *(*this).predecessors_.offset(i as isize)
    }

    #[inline]
    pub unsafe fn set_predecessor_at(this: *mut Self, i: i32, val: *mut BasicBlock) {
        *(*this).predecessors_.offset(i as isize) = val;
    }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool {
        Self::basic_block_type(this) == merge_point_interpreter_frame_state_basic_block_type::kLoopHeader
    }

    #[inline]
    pub unsafe fn exception_handler_was_used(this: *const Self) -> bool {
        Self::basic_block_type(this) == merge_point_interpreter_frame_state_basic_block_type::kExceptionHandlerStart
    }

    #[inline]
    pub unsafe fn is_exception_handler(this: *const Self) -> bool {
        Self::basic_block_type(this) == merge_point_interpreter_frame_state_basic_block_type::kExceptionHandlerStart
            || Self::basic_block_type(this)
                == merge_point_interpreter_frame_state_basic_block_type::kUnusedExceptionHandlerStart
    }

    #[inline]
    pub unsafe fn is_unmerged_loop(this: *const Self) -> bool {
        // If this is a loop and not all predecessors are set, then the loop isn't
        // merged yet.
        Self::is_loop(this) && (*this).predecessors_so_far_ < (*this).predecessor_count_
    }

    #[inline]
    pub unsafe fn basic_block_type(this: *const Self) -> MergePointInterpreterFrameState_BasicBlockType {
        BitField_i32_0_2::base_decode_u32_94e85::<{ BitField_i32_0_2::base_kMask_0a542 }, { base_kShift_185f4 }>(
            (*this).bitfield_,
        )
    }

    #[inline]
    pub unsafe fn is_resumable_loop(this: *const Self) -> bool {
        let res =
            BitField_bool_2_1::base_decode_u32_37bc9::<{ BitField_bool_2_1::base_kMask_79836 }>((*this).bitfield_);
        res
    }

    #[inline]
    pub unsafe fn is_loop_with_peeled_iteration(this: *const Self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>((*this).bitfield_)
    }

    #[inline]
    pub unsafe fn set_is_loop_with_peeled_iteration(this: *mut Self) {
        (*this).bitfield_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*this).bitfield_, true);
    }

    #[inline]
    pub unsafe fn merge_offset(this: *const Self) -> i32 { (*this).merge_offset_ }

    #[inline]
    pub unsafe fn unit(this: *const Self) -> *const MaglevCompilationUnit { (*this).unit_ }

    #[inline]
    pub unsafe fn catch_block_context_register(this: *const Self) -> Register {
        *(*this).catch_block_context_register_()
    }
}

/// For each non-Phi value in the frame state, store its alternative
/// representations to avoid re-converting on Phi creation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState_Alternatives {
    /// For now, Phis are tagged, so only store the tagged alternative.
    pub node_type_: NodeType,
    pub tagged_alternative_: *mut ValueNode,
    pub next_: *mut MergePointInterpreterFrameState_Alternatives,
}

impl MergePointInterpreterFrameState_Alternatives {
    #[inline]
    pub unsafe fn new(node_info: *const NodeInfo) -> Self {
        Self {
            node_type_: if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::kUnknown },
            tagged_alternative_: if !node_info.is_null() {
                NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative_const(node_info))
            } else {
                std::ptr::null_mut::<ValueNode>()
            },
            next_: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn node_type(this: *const Self) -> NodeType { (*this).node_type_ }

    #[inline]
    pub unsafe fn tagged_alternative(this: *const Self) -> *mut ValueNode { (*this).tagged_alternative_ }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

impl MergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn NewExceptionPhi(this: *mut Self, zone: *mut Zone, mut reg: Register) -> *mut ValueNode {
        let result = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__b0367(
            zone,
            0,
            &mut { this },
            &raw mut reg,
        );
        <ThreadedListBase<Phi>>::Add(&raw mut (*this).phis_, result);
        result as *mut ValueNode
    }
}

/// Merge states of loop headers carry additional fields. They are only created
/// by NewForLoop; is_loop() implies that the state is a
/// LoopMergePointInterpreterFrameState.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState {
    pub base: MergePointInterpreterFrameState,
    pub loop_effects_: *const LoopEffects,
    /// The KNA from the backedge (end of the loop).
    pub backedge_known_node_aspects_: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    pub loop_header_effect_epoch_: u32,
    /// The deopt frame for the backedge, in case we want to insert a deopting
    /// conversion during phi untagging. It is set when visiting the JumpLoop.
    pub backedge_deopt_frame_: *mut DeoptFrame,
}

impl LoopMergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn set_loop_effects(this: *mut Self, loop_effects: *mut LoopEffects) {
        (*this).loop_effects_ = loop_effects;
    }

    #[inline]
    pub unsafe fn loop_effects(this: *const Self) -> *const LoopEffects { (*this).loop_effects_ }

    #[inline]
    pub unsafe fn InitializeLoopEffectEpoch(this: *mut Self, aspects: *const KnownNodeAspects) {
        (*this).loop_header_effect_epoch_ = (*aspects).effect_epoch_;
    }

    #[inline]
    pub unsafe fn loop_has_effects(this: *const Self) -> bool {
        (*this).loop_header_effect_epoch_ == KnownNodeAspects::kEffectEpochOverflow
            || (*this).loop_header_effect_epoch_ != (*Self::backedge_known_node_aspects(this)).effect_epoch_
    }

    #[inline]
    pub unsafe fn backedge_deopt_frame(this: *const Self) -> *mut DeoptFrame { (*this).backedge_deopt_frame_ }

    #[inline]
    pub unsafe fn backedge_known_node_aspects(this: *const Self) -> *mut KnownNodeAspects {
        (*this).backedge_known_node_aspects_.get()
    }

    #[inline]
    pub unsafe fn ClearBackedgeKnownNodeAspects(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::reset_KnownNodeAspects_ptr(
            &raw mut (*this).backedge_known_node_aspects_,
            std::ptr::null_mut::<KnownNodeAspects>(),
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut BasicBlock,
        liveness: *const BytecodeLivenessState,
    ) {
        MergePointInterpreterFrameState::ctor(
            this as *mut MergePointInterpreterFrameState,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            merge_point_interpreter_frame_state_basic_block_type::kLoopHeader,
            liveness,
            ContextScopeInfo::new_nullopt_t(nullopt),
        );
        (*this).loop_effects_ = std::ptr::null::<LoopEffects>();
        (*this).backedge_known_node_aspects_ =
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        (*this).loop_header_effect_epoch_ = KnownNodeAspects::kEffectEpochOverflow;
        (*this).backedge_deopt_frame_ = std::ptr::null_mut::<DeoptFrame>();
    }
}

impl MergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn AsLoopHeader(this: *mut Self) -> *mut LoopMergePointInterpreterFrameState {
        this as *mut LoopMergePointInterpreterFrameState
    }

    #[inline]
    pub unsafe fn clear_is_loop(this: *mut Self) {
        if Self::is_loop(this) {
            LoopMergePointInterpreterFrameState::ClearBackedgeKnownNodeAspects(Self::AsLoopHeader(this));
            Self::ClearKnownNodeAspects(this);
        }
        (*this).bitfield_ = BitField_i32_0_2::base_update_u32_T_5b0e5::<
            { BitField_i32_0_2::base_kMask_0a542 },
            { base_kShift_185f4 },
        >((*this).bitfield_, merge_point_interpreter_frame_state_basic_block_type::kDefault);
        (*this).bitfield_ = BitField_bool_2_1::update_u32_bool::<
            { BitField_bool_2_1::base_kMask_79836 },
            { base_kShift_e82a8 },
        >((*this).bitfield_, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopEffects {
    pub context_slot_written: ZoneSet<tuple_ValueNode_ptr_i32>,
    pub objects_written: ZoneSet<*mut ValueNode>,
    pub keys_cleared: ZoneSet<PropertyKey>,
    pub allocations: ZoneSet<*mut InlinedAllocation>,
    pub unstable_aspects_cleared: bool,
    pub elements_kind_transitioned: bool,
    pub may_have_aliasing_contexts: bool,
}

impl LoopEffects {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, loop_header: i32, zone: *mut Zone) {
        <ZoneSet<tuple_ValueNode_ptr_i32>>::ctor(&raw mut (*this).context_slot_written, zone);
        <ZoneSet<*mut ValueNode>>::ctor(&raw mut (*this).objects_written, zone);
        <ZoneSet<PropertyKey>>::ctor(&raw mut (*this).keys_cleared, zone);
        <ZoneSet<*mut InlinedAllocation>>::ctor(&raw mut (*this).allocations, zone);
        (*this).unstable_aspects_cleared = false;
        (*this).elements_kind_transitioned = false;
        (*this).may_have_aliasing_contexts = false;
    }

    #[inline]
    pub unsafe fn WritesContextSlotOffset(this: *const Self, offset: i32) -> bool {
        any_of_85ab(
            set_3e82::__Cr_begin_const_02dad(&raw const (*this).context_slot_written.base),
            set_3e82::__Cr_end_const_c1a97(&raw const (*this).context_slot_written.base),
            LoopEffects_WritesContextSlotOffset_Lambda { offset },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopEffects_WritesContextSlotOffset_Lambda {
    pub offset: i32,
}

impl LoopEffects_WritesContextSlotOffset_Lambda {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32(this: *const Self, key: *const tuple_ValueNode_ptr_i32) -> bool {
        *get_i32_ValueNode_ptr_i32(key) == (*this).offset
    }
}

impl LoopEffects {
    #[inline]
    pub unsafe fn Merge(this: *mut Self, other: *const Self) {
        if !(*this).unstable_aspects_cleared {
            (*this).unstable_aspects_cleared = (*other).unstable_aspects_cleared;
        }
        if !(*this).elements_kind_transitioned {
            (*this).elements_kind_transitioned = (*other).elements_kind_transitioned;
        }
        if !(*this).may_have_aliasing_contexts {
            (*this).may_have_aliasing_contexts = (*other).may_have_aliasing_contexts;
        }
        set_3e82::insert_30ad(
            &raw mut (*this).context_slot_written.base,
            set_3e82::__Cr_begin_const_02dad(&raw const (*other).context_slot_written.base),
            set_3e82::__Cr_end_const_c1a97(&raw const (*other).context_slot_written.base),
        );
        set_ValueNode_ptr_02b1::__Cr_insert_T_T_783_3ed4f(
            &raw mut (*this).objects_written.base,
            set_ValueNode_ptr_02b1::__Cr_begin_const_02dad(&raw const (*other).objects_written.base),
            set_ValueNode_ptr_02b1::__Cr_end_const_c1a97(&raw const (*other).objects_written.base),
        );
        set_PropertyKey_060a::insert_c084(
            &raw mut (*this).keys_cleared.base,
            set_PropertyKey_060a::__Cr_begin_const_02dad(&raw const (*other).keys_cleared.base),
            set_PropertyKey_060a::__Cr_end_const_c1a97(&raw const (*other).keys_cleared.base),
        );
        set_0747::__Cr_insert_T_T_783_3ed4f(
            &raw mut (*this).allocations.base,
            set_0747::__Cr_begin_const_02dad(&raw const (*other).allocations.base),
            set_0747::__Cr_end_const_c1a97(&raw const (*other).allocations.base),
        );
    }
}
