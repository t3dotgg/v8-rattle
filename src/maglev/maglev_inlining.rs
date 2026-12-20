// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-inlining.cc, src/maglev/maglev-inlining.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__vector::vector::__Cr_vector_BasicBlock_ptr_65289;
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, setw};
use crate::lib::ios::{fixed, right};
use crate::lib::queue::priority_queue_64cc;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_a9825};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::compiler::heap_refs::{
    CodeRef, FeedbackCellRef, HeapObjectRef, JSFunctionRef, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper,
    SharedFunctionInfoRef, op_shl,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::diagnostics::code_tracer::{CodeTracer, CodeTracer_StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::{CompilationFlags, MaglevCompilationInfo};
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, MaglevCallSiteInfoCompare};
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::PrintGraph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, NodeMultiProcessor_07b9, ProcessResult, ProcessingState, block_process_result,
    process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    CallKnownJSFunction, CreateClosure, DeoptFrame, ExceptionHandlerInfo, FastCreateClosure, Float64ToTagged,
    HeapConstant, HoleyFloat64ToTagged, Int32ToNumber, IsConstantNode, Node, NodeBase, ReturnedValue, ValueNode,
    number_conversion_mode, value_representation,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspects_Deleter};
use crate::src::maglev::maglev_phase::kInlining;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::IsSmallFunction;
use crate::src::maglev::maglev_tracer::{TraceIdent, TraceInline, TraceLogger, TraceSkip, TraceTry, Tracer, trace_color};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl MaglevCallSiteInfoCompare {
    pub unsafe fn call(this: *mut Self, info1: *const MaglevCallSiteInfo, info2: *const MaglevCallSiteInfo) -> bool {
        (*info1).score < (*info2).score
    }
}

impl MaglevInliner {
    pub unsafe fn GetExistingInlinedSize(this: *const Self, call_site: *mut MaglevCallSiteInfo) -> i32 {
        let call_node = (*call_site).generic_call_node;
        if !CallKnownJSFunction::IsTargetInputConstant(call_node) {
            return 0;
        }
        let target_node = CallKnownJSFunction::TargetInput(call_node).node();
        let constant =
            NodeBase::TryCast::<HeapConstant, { NodeBase::opcode_of_HeapConstant }>(&raw mut (*target_node).base.base);
        if constant.is_null() {
            return 0;
        }
        let ref_ = HeapConstant::ref_(constant);
        if !ObjectRef::IsJSFunction(&raw const ref_.base) {
            return 0;
        }
        let function = ObjectRef::AsJSFunction(&raw const ref_.base);
        let code = JSFunctionRef::code(&raw const function, Self::broker(this));
        if !code.to_bool() {
            return 0;
        }
        let size = CodeRef::GetInlinedBytecodeSize(OptionalRef_ArrowOperatorHelper::<CodeRef>::op_arrow(
            &mut code.compiler_op_arrow_const_9d4ac(),
        )) as i32;
        if size > 0 {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::op_shl_i8_array_ref::<44>(
                            TraceLogger::op_shl_TraceIdent_ref(t_1.live(), TraceIdent { _empty: 0 }),
                            c"Existing opt code's inlined bytecode size: ".as_ptr() as *const [i8; 44],
                        ),
                        size,
                    );
                }
            }
        }
        size
    }

    pub unsafe fn CanInlineCall(this: *mut Self) -> bool {
        // We stop inlining entirely if the small budget is exhausted.
        // Inlining decisions after that become bad if we stop inlining small
        // functions, but keep inlining large ones.
        !priority_queue_64cc::__Cr_empty_const_0c12c(
            Graph::inlineable_calls((*this).graph_) as *const priority_queue_64cc
        ) && Graph::total_inlined_bytecode_size_small((*this).graph_)
            < (*this).flags_.max_inlined_bytecode_size_small_total
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearCallSiteKnaScope {
    pub call_site_: *mut MaglevCallSiteInfo,
}

impl rt::Destroy for ClearCallSiteKnaScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearCallSiteKnaScope) { ClearCallSiteKnaScope::dtor(this) }
}

impl ClearCallSiteKnaScope {
    #[inline]
    pub unsafe fn new(call_site: *mut MaglevCallSiteInfo) -> Self { Self { call_site_: call_site } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::reset_KnownNodeAspects_ptr(
            &raw mut (*(*this).call_site_).caller_details.known_node_aspects,
            std::ptr::null_mut::<KnownNodeAspects>(),
        );
    }
}

impl MaglevInliner {
    pub unsafe fn InlineCallSites(this: *mut Self) -> bool {
        while !priority_queue_64cc::__Cr_empty_const_0c12c(
            Graph::inlineable_calls((*this).graph_) as *const priority_queue_64cc
        ) {
            let call_site = Self::ChooseNextCallSite(this);
            let _clear_kna = rt::scoped(ClearCallSiteKnaScope::new(call_site));
            let shared = CallKnownJSFunction::shared_function_info((*call_site).generic_call_node);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::op_shl_i8_array_ref::<10>(
                            TraceLogger::op_shl_f32(
                                TraceLogger::op_shl___iom_t5(
                                    TraceLogger::op_shl_fn(
                                        TraceLogger::op_shl___iom_t6(
                                            TraceLogger::op_shl_fn(
                                                TraceLogger::op_shl_i8_array_ref::<8>(
                                                    TraceLogger::op_shl(t_1.live(), &{
                                                        let mut v_2 = rt::room!(TraceTry);
                                                        v_2.shared = shared;
                                                        v_2
                                                    }),
                                                    c"Score: ".as_ptr() as *const [i8; 8],
                                                ),
                                                Some(right),
                                            ),
                                            setw(6),
                                        ),
                                        Some(fixed),
                                    ),
                                    __Cr_setprecision_i32_62ece(2),
                                ),
                                (*call_site).score,
                            ),
                            c", Node: n".as_ptr() as *const [i8; 10],
                        ),
                        MaglevGraphLabeller::NodeId(
                            Graph::graph_labeller((*this).graph_),
                            &raw const (*(*call_site).generic_call_node).base.base,
                        ),
                    );
                }
            }
            let small_exhausted = Graph::total_inlined_bytecode_size_small((*this).graph_)
                > (*this).flags_.max_inlined_bytecode_size_small_total;
            if small_exhausted {
                // We stop inlining entirely if the small budget is exhausted.
                // Inlining decisions after that become bad if we stop inlining small
                // functions, but keep inlining large ones.
                MaglevCompilationInfo::set_could_not_inline_all_candidates(Graph::compilation_info((*this).graph_));
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_6, TraceLogger);
                        TraceLogger::ctor(t_6.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_TraceColor(
                            TraceLogger::op_shl_i8_array_ref::<2>(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::op_shl_i8_array_ref::<4>(
                                        TraceLogger::op_shl_i32(
                                            TraceLogger::op_shl_i8_array_ref::<25>(
                                                TraceLogger::op_shl_TraceColor(
                                                    TraceLogger::op_shl_TraceIdent_ref(
                                                        t_6.live(),
                                                        TraceIdent { _empty: 0 },
                                                    ),
                                                    trace_color::kRed,
                                                ),
                                                c"Small budget exhausted (".as_ptr() as *const [i8; 25],
                                            ),
                                            Graph::total_inlined_bytecode_size_small((*this).graph_),
                                        ),
                                        c" > ".as_ptr() as *const [i8; 4],
                                    ),
                                    (*this).flags_.max_inlined_bytecode_size_small_total,
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            trace_color::kReset,
                        );
                    }
                }
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_8, TraceLogger);
                        TraceLogger::ctor(t_8.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_TraceSkip_ref(t_8.live(), &{
                            let mut v_9 = rt::room!(TraceSkip);
                            v_9.shared = shared;
                            v_9
                        });
                    }
                }
                break;
            }
            let is_small = IsSmallFunction(
                (*call_site).bytecode_length,
                (*call_site).caller_details.arguments,
                CallKnownJSFunction::use_repr_hints((*call_site).generic_call_node),
                &raw const (*this).flags_,
            );
            if !is_small {
                let estimated_size =
                    (*call_site).bytecode_length.wrapping_add(Self::GetExistingInlinedSize(this, call_site));
                if Graph::total_inlined_bytecode_size((*this).graph_).wrapping_add(estimated_size)
                    > (*this).flags_.max_inlined_bytecode_size_cumulative
                {
                    MaglevCompilationInfo::set_could_not_inline_all_candidates(Graph::compilation_info((*this).graph_));
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::temp!(t_10, TraceLogger);
                            TraceLogger::ctor(t_10.p(), &raw const (*this).tracer_);
                            TraceLogger::op_shl_TraceColor(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_i32(
                                        TraceLogger::op_shl_i8_array_ref::<4>(
                                            TraceLogger::op_shl_i32(
                                                TraceLogger::op_shl_i8_array_ref::<4>(
                                                    TraceLogger::op_shl_i32(
                                                        TraceLogger::op_shl_i8_array_ref::<39>(
                                                            TraceLogger::op_shl_TraceColor(
                                                                TraceLogger::op_shl_TraceIdent_ref(
                                                                    t_10.live(),
                                                                    TraceIdent { _empty: 0 },
                                                                ),
                                                                trace_color::kRed,
                                                            ),
                                                            c"Main budget exhausted with candidate (".as_ptr()
                                                                as *const [i8; 39],
                                                        ),
                                                        Graph::total_inlined_bytecode_size((*this).graph_),
                                                    ),
                                                    c" + ".as_ptr() as *const [i8; 4],
                                                ),
                                                estimated_size,
                                            ),
                                            c" > ".as_ptr() as *const [i8; 4],
                                        ),
                                        (*this).flags_.max_inlined_bytecode_size_cumulative,
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                trace_color::kReset,
                            );
                        }
                    }
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::temp!(t_12, TraceLogger);
                            TraceLogger::ctor(t_12.p(), &raw const (*this).tracer_);
                            TraceLogger::op_shl_TraceSkip_ref(t_12.live(), &{
                                let mut v_13 = rt::room!(TraceSkip);
                                v_13.shared = shared;
                                v_13
                            });
                        }
                    }
                    continue;
                }
            }
            let result = Self::BuildInlineFunction(this, call_site, is_small);
            if result == maglev_inliner_inlining_result::kAbort {
                return false;
            }
            if result == maglev_inliner_inlining_result::kFail {
                continue;
            }
            // Remove unreachable blocks if we have any.
            if Graph::may_have_unreachable_blocks((*this).graph_) {
                Graph::RemoveUnreachableBlocks((*this).graph_);
            }
            if Self::ShouldPrintMaglevGraph(this) {
                Self::PrintMaglevGraph(
                    this,
                    c"After inlining".as_ptr(),
                    OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(
                        CallKnownJSFunction::shared_function_info((*call_site).generic_call_node),
                    ),
                );
            }
        }
        true
    }

    pub unsafe fn RunOptimizer(this: *mut Self) {
        rt::local!(exception_handler_tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(exception_handler_tracker, (*this).graph_);
        let _exception_handler_tracker = rt::guard(exception_handler_tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, (*this).graph_, exception_handler_tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, (*this).graph_, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        let mut optimization_pass =
            GraphProcessor::<NodeMultiProcessor_07b9>::new_f4ea(optimizer, exception_handler_tracker, kna_processor);
        GraphProcessor::<NodeMultiProcessor_07b9>::maglev_ProcessGraph_Graph_ptr_48be9(
            &raw mut optimization_pass,
            (*this).graph_,
        );
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks((*this).graph_) {
            Graph::RemoveUnreachableBlocks((*this).graph_);
        }
        if Self::ShouldPrintMaglevGraph(this) {
            Self::PrintMaglevGraph(this, c"After optimization".as_ptr(), OptionalRef::<SharedFunctionInfoRef>::new());
        }
    }

    pub unsafe fn Run(this: *mut Self) -> bool {
        if priority_queue_64cc::__Cr_empty_const_0c12c(
            Graph::inlineable_calls((*this).graph_) as *const priority_queue_64cc
        ) {
            return true;
        }
        // Only the Turbolev pipeline runs the optimizer in a later phase.
        let always_run_optimizer = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph_));
        let mut result = true;
        while Self::CanInlineCall(this) {
            (*this).returned_constant_function_ = false;
            if !Self::InlineCallSites(this) {
                result = false;
                break;
            }
            if always_run_optimizer || (*this).returned_constant_function_ {
                Self::RunOptimizer(this);
            }
        }
        // If inlining stopped early (e.g. when the small-function budget was
        // exhausted), release the remaining call sites' KnownNodeAspects back to the
        // compilation's KNAPool before subsequent optimizer passes.
        while !priority_queue_64cc::__Cr_empty_const_0c12c(
            Graph::inlineable_calls((*this).graph_) as *const priority_queue_64cc
        ) {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::reset_KnownNodeAspects_ptr(
                &raw mut (*Self::ChooseNextCallSite(this)).caller_details.known_node_aspects,
                std::ptr::null_mut::<KnownNodeAspects>(),
            );
        }
        if !result {
            return false;
        }
        // Clear conversion, identities and ReturnedValues uses from deopt frames.
        Graph::UnwrapDeoptFrames((*this).graph_);
        true
    }

    pub unsafe fn ChooseNextCallSite(this: *mut Self) -> *mut MaglevCallSiteInfo {
        let call_site = *priority_queue_64cc::__Cr_top_const_a80b8(
            Graph::inlineable_calls((*this).graph_) as *const priority_queue_64cc
        );
        priority_queue_64cc::__Cr_pop_209e0(Graph::inlineable_calls((*this).graph_) as *mut priority_queue_64cc);
        call_site
    }
}

pub unsafe fn IsMatchingTarget(
    broker: *mut JSHeapBroker,
    function: *mut ValueNode,
    feedback_cell: FeedbackCellRef,
    shared: SharedFunctionInfoRef,
) -> bool {
    let fast_closure = NodeBase::TryCast::<FastCreateClosure, { NodeBase::opcode_of_FastCreateClosure }>(
        &raw mut (*function).base.base,
    );
    if !fast_closure.is_null() {
        return ObjectRef::equals(&FastCreateClosure::feedback_cell(fast_closure).base.base, feedback_cell.base.base)
            && ObjectRef::equals(&FastCreateClosure::shared_function_info(fast_closure).base.base, shared.base.base);
    }
    let slow_closure =
        NodeBase::TryCast::<CreateClosure, { NodeBase::opcode_of_CreateClosure }>(&raw mut (*function).base.base);
    if !slow_closure.is_null() {
        return ObjectRef::equals(&CreateClosure::feedback_cell(slow_closure).base.base, feedback_cell.base.base)
            && ObjectRef::equals(&CreateClosure::shared_function_info(slow_closure).base.base, shared.base.base);
    }
    if IsConstantNode(NodeBase::opcode(&raw const (*function).base.base)) {
        let constant =
            NodeBase::TryCast::<HeapConstant, { NodeBase::opcode_of_HeapConstant }>(&raw mut (*function).base.base);
        return !constant.is_null()
            && ObjectRef::IsJSFunction(&HeapConstant::ref_(constant).base)
            && ObjectRef::equals(
                &JSFunctionRef::raw_feedback_cell(&ObjectRef::AsJSFunction(&HeapConstant::ref_(constant).base), broker)
                    .base
                    .base,
                feedback_cell.base.base,
            )
            && ObjectRef::equals(
                &JSFunctionRef::shared(&ObjectRef::AsJSFunction(&HeapConstant::ref_(constant).base), broker).base.base,
                shared.base.base,
            );
    }
    true
}

impl MaglevInliner {
    pub unsafe fn BuildInlineFunction(
        this: *mut Self,
        call_site: *mut MaglevCallSiteInfo,
        is_small: bool,
    ) -> MaglevInliner_InliningResult {
        let mut call_node = (*call_site).generic_call_node;
        let call_block = NodeBase::owner(&raw const (*call_node).base.base);
        let caller_details = &raw mut (*call_site).caller_details;
        let caller_deopt_frame = (*caller_details).deopt_frame;
        let caller_unit = DeoptFrame::GetCompilationUnit(caller_deopt_frame);
        let shared = CallKnownJSFunction::shared_function_info(call_node);
        if call_block.is_null() || BasicBlock::is_dead(call_block) {
            // The block containing the call is unreachable, and it was previously
            // removed. Do not try to inline the call.
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i8_array_ref::<46>(
                        TraceLogger::op_shl_TraceSkip_ref(t_1.live(), &{
                            let mut v_2 = rt::room!(TraceSkip);
                            v_2.shared = shared;
                            v_2
                        }),
                        c"The block containing the call is unreachable.".as_ptr() as *const [i8; 46],
                    );
                }
            }
            return maglev_inliner_inlining_result::kFail;
        }
        let function = ValueNode::Unwrap(CallKnownJSFunction::TargetInput(call_node).node());
        if !IsMatchingTarget(Self::broker(this), function, (*call_site).feedback_cell, shared) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_3, TraceLogger);
                    TraceLogger::ctor(t_3.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i8_array_ref::<51>(
                        TraceLogger::op_shl_TraceSkip_ref(t_3.live(), &{
                            let mut v_4 = rt::room!(TraceSkip);
                            v_4.shared = shared;
                            v_4
                        }),
                        c"Target does not match call site; truncating block.".as_ptr() as *const [i8; 51],
                    );
                }
            }
            // The preceding CheckInstanceType / CheckValue in call_block will
            // unconditionally eager-deopt before reaching call_node, so call_node and
            // the remainder of call_block are unreachable.
            BasicBlock::TruncateAt(call_block, call_node as *mut Node);
            BasicBlock::OverwriteControlWithAbort(call_block, abort_reason::kUnreachable);
            Graph::set_may_have_unreachable_blocks((*this).graph_, true);
            return maglev_inliner_inlining_result::kDone;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
            && Tracer::IsEnabled(&raw const (*this).tracer_)
        {
            {
                rt::temp!(t_5, TraceLogger);
                TraceLogger::ctor(t_5.p(), &raw const (*this).tracer_);
                TraceLogger::op_shl_TraceInline_ref(t_5.live(), &{
                    let mut v_6 = rt::room!(TraceInline);
                    v_6.shared = shared;
                    v_6
                });
            }
        }
        // Check if the catch block might become unreachable, ie, the call is the
        // only instance of a throwable node in this block to the same catch block.
        let call_exception_handler_info = NodeBase::exception_handler_info(&raw mut (*call_node).base.base);
        let mut catch_block_might_be_unreachable = false;
        if ExceptionHandlerInfo::HasExceptionHandler(call_exception_handler_info)
            && !ExceptionHandlerInfo::ShouldLazyDeopt(call_exception_handler_info)
        {
            let mut catch_block = ExceptionHandlerInfo::catch_block(call_exception_handler_info);
            catch_block_might_be_unreachable = true;
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_83f25(
                call_block,
                &mut MaglevInliner_BuildInlineFunction_Lambda_265 {
                    call_node: &raw mut call_node,
                    catch_block: &raw mut catch_block,
                    catch_block_might_be_unreachable: &raw mut catch_block_might_be_unreachable,
                },
            );
        }
        // Remove unreachable catch block if no throwable nodes were added during
        // inlining.
        // TODO(victorgomes): Improve this: track if we didnt indeed add a throwable
        // node.
        if catch_block_might_be_unreachable {
            Graph::set_may_have_unreachable_blocks((*this).graph_, true);
        }
        // Truncate the basic block.
        rt::local!(rem_nodes_in_call_block, ZoneVector<*mut Node>);
        BasicBlock::Split(rem_nodes_in_call_block, call_block, call_node as *mut Node, Self::zone(this));
        // Create a new compilation unit.
        let context = ValueNode::Unwrap(CallKnownJSFunction::ContextInput(call_node).node());
        let inner_unit = MaglevCompilationUnit::NewInner(
            Self::zone(this),
            caller_unit,
            shared,
            (*call_site).feedback_cell,
            context,
            function,
        );
        let start_node_count = Graph::total_nodes((*this).graph_);
        // This can be invalidated by a previous inlining and it was not propagated to
        // this node.
        // TODO(victorgomes): Check if we should maintain this. We could also clear
        // unstable maps here.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation((*call_site).caller_details.known_node_aspects.op_arrow());
        // Create a new graph builder for the inlined function.
        let local_isolate = JSHeapBroker::local_isolate_or_isolate(Self::broker(this));
        rt::local!(inner_graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            inner_graph_builder,
            local_isolate,
            inner_unit,
            (*this).graph_,
            &raw mut (*call_site).caller_details,
        );
        let _inner_graph_builder = rt::guard(inner_graph_builder);
        // Make sure the arguments identities and conversions are unwrapped, so they
        // don't leak to the graph builder, nor to the interpreter frame state.
        for node in rt::each((*call_site).caller_details.arguments.begin(), (*call_site).caller_details.arguments.end())
        {
            *node = ValueNode::Unwrap(*node);
        }
        // Update caller deopt frame with inlined arguments.
        (*caller_details).deopt_frame = MaglevGraphBuilder::AddInlinedArgumentsToDeoptFrame(
            inner_graph_builder,
            caller_deopt_frame,
            inner_unit,
            CallKnownJSFunction::TargetInput(call_node).node(),
            (*call_site).caller_details.arguments,
        );
        // We truncate the graph to build the function in-place, preserving the
        // invariant that all jumps move forward (except JumpLoop).
        rt::local!(saved_bb, __Cr_vector_BasicBlock_ptr_65289);
        Self::TruncateGraphAt(saved_bb, this, call_block);
        let _saved_bb = rt::guard(saved_bb);
        let control_node = BasicBlock::reset_control_node(call_block);
        // Set the inner graph builder to build in the truncated call block.
        MaglevGraphBuilder::set_current_block(inner_graph_builder, call_block);
        // TODO(victorgomes): Fix use count. BuildInlineFunction uses the nodes from
        // caller_details.arguments as input instead of the call_node inputs. But we
        // remove the uses from the call node_inputs when overwriting the returned
        // value.
        let result = MaglevGraphBuilder::BuildInlineFunction(
            inner_graph_builder,
            DeoptFrame::GetSourcePosition(caller_deopt_frame),
            context,
            function,
            ValueNode::Unwrap(CallKnownJSFunction::NewTargetInput(call_node).node()),
        );
        // Budget accounting. We distinguish between small and regular function
        // inlining budgets, where the small budget is
        // essentially unlimited, while resources in the regular budget are scarce.
        //
        // Functions are "small" depending on their bytecode length
        // (`is_small`); additionally, they may be "small" if the generated graph
        // contains few nodes (`is_small_graph`).
        //
        // Note that `is_small_graph` may disagree with `is_small`, and thus
        // accounting may use a different budget than the entry checks (ie whether
        // the function should be inlined). These discrepancies are okay - the intent
        // is that `is_small_graph` functions do not consume scarce regular budget
        // resources.
        let generated_node_count = Graph::total_nodes((*this).graph_).wrapping_sub(start_node_count);
        let _cmp = CmpGEImpl_i32_i32(generated_node_count, 0);
        rt::check!(_cmp, V8_Fatal, c"generated_node_count >= 0");
        let bytecode_length = (*call_site).bytecode_length;
        let is_small_graph = generated_node_count <= (*v8_flags.p()).maglev_max_small_graph_size.to_i32();
        if is_small || is_small_graph {
            (*caller_details).is_small_function = true;
            Graph::add_inlined_bytecode_size_small((*this).graph_, bytecode_length);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_7, TraceLogger);
                    TraceLogger::ctor(t_7.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::op_shl_i8_array_ref::<6>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<25>(
                                    TraceLogger::op_shl_i32(
                                        TraceLogger::op_shl_i8_array_ref::<11>(
                                            TraceLogger::op_shl_TraceIdent_ref(t_7.live(), TraceIdent { _empty: 0 }),
                                            c"Generated ".as_ptr() as *const [i8; 11],
                                        ),
                                        generated_node_count,
                                    ),
                                    c" nodes. small_budget += ".as_ptr() as *const [i8; 25],
                                ),
                                bytecode_length,
                            ),
                            c" ~~> ".as_ptr() as *const [i8; 6],
                        ),
                        Graph::total_inlined_bytecode_size_small((*this).graph_),
                    );
                }
            }
        } else {
            Graph::add_inlined_bytecode_size((*this).graph_, bytecode_length);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_inlining
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_9, TraceLogger);
                    TraceLogger::ctor(t_9.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::op_shl_i8_array_ref::<6>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<27>(
                                    TraceLogger::op_shl_i32(
                                        TraceLogger::op_shl_i8_array_ref::<11>(
                                            TraceLogger::op_shl_TraceIdent_ref(t_9.live(), TraceIdent { _empty: 0 }),
                                            c"Generated ".as_ptr() as *const [i8; 11],
                                        ),
                                        generated_node_count,
                                    ),
                                    c" nodes. regular_budget += ".as_ptr() as *const [i8; 27],
                                ),
                                bytecode_length,
                            ),
                            c" ~~> ".as_ptr() as *const [i8; 6],
                        ),
                        Graph::total_inlined_bytecode_size((*this).graph_),
                    );
                }
            }
        }
        if MaglevGraphBuilder::should_abort_compilation(inner_graph_builder) {
            return maglev_inliner_inlining_result::kAbort;
        }
        if result.base.IsDoneWithAbort() {
            // Since the rest of the block is dead, these nodes don't belong
            // to any basic block anymore.
            for node in rt::values(
                ZoneVector::<*mut Node>::begin(rem_nodes_in_call_block),
                ZoneVector::<*mut Node>::end(rem_nodes_in_call_block),
            ) {
                if node.is_null() {
                    continue;
                }
                NodeBase::set_owner(node as *mut NodeBase, std::ptr::null_mut::<BasicBlock>());
            }
            // Restore the rest of the graph.
            for bb in rt::values(
                __Cr_vector_BasicBlock_ptr_65289::begin(saved_bb).__i_,
                __Cr_vector_BasicBlock_ptr_65289::end(saved_bb).__i_,
            ) {
                Graph::Add((*this).graph_, bb);
            }
            BasicBlock::RemovePredecessorFollowing(call_block, control_node);
            // TODO(victorgomes): We probably don't need to iterate all the graph to
            // remove unreachable blocks, but only the successors of control_node in
            // saved_bbs.
            Graph::set_may_have_unreachable_blocks((*this).graph_, true);
            return maglev_inliner_inlining_result::kDone;
        }
        let returned_value = ValueNode::Unwrap(result.base.value());
        let constant = ValueNode::TryGetConstant(returned_value, Self::broker(this));
        if constant.to_bool() {
            if ObjectRef::Is_JSFunction(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                &mut constant.compiler_op_arrow_const_7a341(),
            ) as *const ObjectRef)
            {
                (*this).returned_constant_function_ = true;
            }
        }
        // Resume execution using the final block of the inner builder.
        // Add remaining nodes to the final block and use the control flow of the
        // old call block.
        let final_block: *mut BasicBlock = {
            rt::local!(t_11, ZoneVector<*mut Node>);
            ZoneVector::<*mut Node>::internal_ctor_T_c54d3(t_11, rem_nodes_in_call_block);
            MaglevGraphBuilder::FinishInlinedBlockForCaller(inner_graph_builder, control_node, t_11)
        };
        // Update the predecessor of the successors of the {final_block}, that were
        // previously pointing to {call_block}.
        BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_6075c(
            final_block,
            &mut MaglevInliner_BuildInlineFunction_Lambda_406 { call_block, final_block },
        );
        // Restore the rest of the graph.
        for bb in rt::values(
            __Cr_vector_BasicBlock_ptr_65289::begin(saved_bb).__i_,
            __Cr_vector_BasicBlock_ptr_65289::end(saved_bb).__i_,
        ) {
            Graph::Add((*this).graph_, bb);
        }
        NodeBase::OverwriteWithReturnValue(&raw mut (*call_node).base.base, returned_value);
        maglev_inliner_inlining_result::kDone
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInliner_BuildInlineFunction_Lambda_265 {
    pub call_node: *mut *mut CallKnownJSFunction,
    pub catch_block: *mut *mut BasicBlock,
    pub catch_block_might_be_unreachable: *mut bool,
}

impl MaglevInliner_BuildInlineFunction_Lambda_265 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut NodeBase) {
        if node == &raw mut (**(*this).call_node).base.base {
            return;
        }
        if NodeBase::GetLiveCatchBlock(node) == *(*this).catch_block {
            *(*this).catch_block_might_be_unreachable = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInliner_BuildInlineFunction_Lambda_406 {
    pub call_block: *mut BasicBlock,
    pub final_block: *mut BasicBlock,
}

impl MaglevInliner_BuildInlineFunction_Lambda_406 {
    #[inline]
    pub unsafe fn call(this: *const Self, successor: *mut BasicBlock) {
        MaglevInliner::UpdatePredecessorsOf(successor, (*this).call_block, (*this).final_block);
    }
}

impl MaglevInliner {
    /// Truncates the graph at the given basic block `block`.  All blocks
    /// following `block` (exclusive) are removed from the graph and returned.
    /// `block` itself is removed from the graph and not returned.
    pub unsafe fn TruncateGraphAt(ret: *mut __Cr_vector_BasicBlock_ptr_65289, this: *mut Self, block: *mut BasicBlock) {
        // TODO(victorgomes): Consider using a linked list of basic blocks in Maglev
        // instead of a vector.
        let it = __Cr_find_T_T_T_232_68ed5::<BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph_)),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph_)),
            &raw const block,
        );
        let _cmp = base_CmpNEImpl_T_T_425_a9825::<*mut BasicBlock>(
            it,
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph_)),
        );
        rt::check!(_cmp, V8_Fatal, c"it != graph_->blocks().end()");
        let index = __Cr_distance_T_T_73_f178b::<*mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph_)),
            it,
        ) as usize;
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_T_211_fca0f(
            ret,
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph_)).add(index).add(1),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph_)),
        );
        let _saved_bb = rt::guard(ret);
        ZoneVector::<*mut BasicBlock>::internal_resize_usize_c82b9(Graph::blocks((*this).graph_), index);
        core::mem::forget(_saved_bb);
    }

    pub unsafe fn GetCodeTracer(this: *const Self) -> *mut CodeTracer {
        Isolate::GetCodeTracer(JSHeapBroker::isolate(Graph::broker((*this).graph_)))
    }

    pub unsafe fn PrintMaglevGraph(this: *mut Self, msg: *const i8, ref_: OptionalRef<SharedFunctionInfoRef>) {
        if MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph_)) {
            let code_tracer = Self::GetCodeTracer(this);
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
            let _tracing_scope = rt::guard(tracing_scope);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()),
                    msg,
                ),
                c" ".as_ptr(),
            );
            if ref_.to_bool() {
                op_shl(CodeTracer_StreamScope::stream(tracing_scope), ref_.compiler_op_deref_const_3823a().base.base);
            }
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"-----".as_ptr()),
                Some(endl_i8_char_traits_i8),
            );
            PrintGraph(CodeTracer_StreamScope::stream(tracing_scope), (*this).graph_, kInlining);
        } else {
            // TODO(victorgomes): port maglev printing to use the code tracer?
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n----- ".as_ptr()), msg),
                c" ".as_ptr(),
            );
            if ref_.to_bool() {
                op_shl(cout.p(), ref_.compiler_op_deref_const_3823a().base.base);
            }
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"-----".as_ptr()),
                Some(endl_i8_char_traits_i8),
            );
            PrintGraph(cout.p(), (*this).graph_, kInlining);
        }
    }

    pub unsafe fn UpdatePredecessorsOf(block: *mut BasicBlock, prev_pred: *mut BasicBlock, new_pred: *mut BasicBlock) {
        if !BasicBlock::has_state(block) {
            BasicBlock::set_predecessor(block, new_pred);
            return;
        }
        let predecessor_id = BasicBlock::get_predecessor_index(block, prev_pred);
        if predecessor_id >= 0 {
            MergePointInterpreterFrameState::set_predecessor_at(BasicBlock::state(block), predecessor_id, new_pred);
        }
    }
}

impl ReturnedValueRepresentationSelector {
    pub unsafe fn Process_ReturnedValue_ptr(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(&raw const (*node).base.base) {
            return process_result::kRemove;
        }
        // TODO(victorgomes): Use KNA to create better conversion nodes?
        let input = ValueNode::UnwrapIdentities(NodeBase::input(&raw mut (*node).base.base.base.base, 0).node());
        match ValueNode::value_representation(input) {
            value_representation::kInt32 => {
                Int32ToNumber::SetMode(
                    NodeBase::OverwriteWith_Int32ToNumber(&raw mut (*node).base.base.base.base),
                    number_conversion_mode::kCanonicalizeSmi,
                );
            }
            value_representation::kUint32 => {
                NodeBase::OverwriteWith_Uint32ToNumber(&raw mut (*node).base.base.base.base);
            }
            value_representation::kFloat64 => {
                NodeBase::OverwriteWith_Float64ToTagged(&raw mut (*node).base.base.base.base);
                // Note: it's important to use kCanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                Float64ToTagged::SetMode(
                    NodeBase::Cast::<Float64ToTagged>(&raw mut (*node).base.base.base.base),
                    number_conversion_mode::kCanonicalizeSmi,
                );
            }
            value_representation::kHoleyFloat64 => {
                NodeBase::OverwriteWith_HoleyFloat64ToTagged(&raw mut (*node).base.base.base.base);
                // Note: it's important to use kCanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                HoleyFloat64ToTagged::SetMode(
                    NodeBase::Cast::<HoleyFloat64ToTagged>(&raw mut (*node).base.base.base.base),
                    number_conversion_mode::kCanonicalizeSmi,
                );
            }
            value_representation::kIntPtr => {
                NodeBase::OverwriteWith_IntPtrToNumber(&raw mut (*node).base.base.base.base);
            }
            value_representation::kTagged | value_representation::kRawPtr | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        process_result::kRevisit
    }
}

/// We assume that we have visited all the deopt infos at this point.
/// That means that we don't have any uses of ReturnedValue in deopt infos.
/// If the node has an use > 0, we must create a conversion to tagged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnedValueRepresentationSelector {
    pub _empty: u8,
}

impl ReturnedValueRepresentationSelector {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInliner {
    pub graph_: *mut Graph,
    pub tracer_: Tracer,
    pub flags_: CompilationFlags,
    pub returned_constant_function_: bool,
}

impl rt::Destroy for MaglevInliner {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevInliner) { MaglevInliner::dtor(this) }
}

impl MaglevInliner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tracer::dtor(&raw mut (*this).tracer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        Tracer::ctor_MaglevCompilationInfo_ptr(&raw mut (*this).tracer_, Graph::compilation_info(graph));
        (*this).flags_ = *MaglevCompilationInfo::flags(Graph::compilation_info(graph));
        (*this).returned_constant_function_ = false;
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { Graph::broker((*this).graph_) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool { Graph::is_tracing_enabled((*this).graph_) }
}

pub type MaglevInliner_InliningResult = i32;
pub mod maglev_inliner_inlining_result {
    pub const kDone: i32 = 0;
    pub const kFail: i32 = 1;
    pub const kAbort: i32 = 2;
}

impl MaglevInliner {
    #[inline]
    pub unsafe fn ShouldPrintMaglevGraph(this: *const Self) -> bool {
        if MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph_)) {
            return (*v8_flags.p()).trace_turbo_graph.to_bool() || (*v8_flags.p()).print_turbolev_frontend.to_bool();
        }
        (*v8_flags.p()).print_maglev_graphs.to_bool() && Self::is_tracing_enabled(this)
    }
}
