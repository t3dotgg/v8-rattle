// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-inlining.cc, src/maglev/maglev-inlining.h

use crate::imports::cout;
use crate::lib::algorithm::find_ptr;
use crate::lib::iomanip::{__iom_t5, __iom_t6, setprecision_2, setw};
use crate::lib::ios::{fixed, ios_base, right};
use crate::lib::iterator::distance;
use crate::lib::memory::unique_ptr;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::queue::PriorityQueueMaglevCallSiteInfo;
use crate::lib::vector::VectorBasicBlockPtrAllocator_2;
use crate::src::base::logging::{check_ge, cmp_ne_impl_ptr_2, unreachable, v8_fatal};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, CodeRef, FeedbackCellRef, HeapObjectRef, JSFunctionRef, ObjectRef, OptionalRef,
    SharedFunctionInfoRef, print_object_ref,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::ostream::endl;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_basic_block;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::{CompilationFlags, MaglevCompilationInfo};
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Call, Graph, MaglevCallSiteInfoCompare};
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::print_graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, NodeMultiProcessorMaglevGraphOptimizer, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    CallKnownJSFunction, CreateClosure, DeoptFrame, ExceptionHandlerInfo, FastCreateClosure, Float64ToTagged,
    HeapConstant, HoleyFloat64ToTagged, Int32ToNumber, Node, NodeBase, NumberConversionMode, ReturnedValue, ValueNode,
    ValueRepresentation, is_constant_node,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspectsDeleter};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::is_small_function;
use crate::src::maglev::maglev_tracer::{TraceColor, TraceIdent, TraceInline, TraceLogger, TraceSkip, TraceTry, Tracer};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }
}

pub trait PostProcessBasicBlock: Sized {
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PostProcessBasicBlock for ReturnedValueRepresentationSelector {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        ReturnedValueRepresentationSelector::post_process_basic_block(this, block)
    }
}

pub trait PreProcessBasicBlock: Sized {
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PreProcessBasicBlock for ReturnedValueRepresentationSelector {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        ReturnedValueRepresentationSelector::pre_process_basic_block(this, block)
    }
}

pub trait Process_2: Sized {
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult;
}

impl Process_2 for ReturnedValueRepresentationSelector {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        ReturnedValueRepresentationSelector::process(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInliner {
    pub graph: *mut Graph,
    pub tracer: Tracer,
    pub flags: CompilationFlags,
    pub returned_constant_function: bool,
}

impl MaglevInliner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InliningResult {
    Done,
    Fail,
    Abort,
}

impl MaglevInliner {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        (*this).graph = graph;
        Tracer::construct(&raw mut (*this).tracer, Graph::compilation_info(graph));
        (*this).flags = *MaglevCompilationInfo::flags(Graph::compilation_info(graph));
        (*this).returned_constant_function = false;
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { Graph::broker((*this).graph) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph) }

    #[inline]
    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool { Graph::is_tracing_enabled((*this).graph) }

    #[inline]
    pub unsafe fn should_print_maglev_graph(this: *const Self) -> bool {
        if MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph)) {
            return (*V8_FLAGS.p()).trace_turbo_graph.to_bool() || (*V8_FLAGS.p()).print_turbolev_frontend.to_bool();
        }
        (*V8_FLAGS.p()).print_maglev_graphs.to_bool() && Self::is_tracing_enabled(this)
    }
}

impl rt::Destroy for MaglevInliner {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevInliner) { MaglevInliner::destroy(this) }
}

impl MaglevCallSiteInfoCompare {
    pub unsafe fn call(this: *mut Self, info1: *const MaglevCallSiteInfo, info2: *const MaglevCallSiteInfo) -> bool {
        (*info1).score < (*info2).score
    }
}

impl MaglevInliner {
    pub unsafe fn get_existing_inlined_size(this: *const Self, call_site: *mut MaglevCallSiteInfo) -> i32 {
        let call_node = (*call_site).generic_call_node;
        if !CallKnownJSFunction::is_target_input_constant(call_node) {
            return 0;
        }
        let target_node = CallKnownJSFunction::target_input(call_node).node();
        let constant = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
            &raw mut (*target_node).base.base,
        );
        if constant.is_null() {
            return 0;
        }
        let ref_ = HeapConstant::ref_(constant);
        if !ObjectRef::is_js_function(&raw const ref_.base) {
            return 0;
        }
        let function = ObjectRef::as_js_function(&raw const ref_.base);
        let code = JSFunctionRef::code(&raw const function, Self::broker(this));
        if !code.to_bool() {
            return 0;
        }
        let size = CodeRef::get_inlined_bytecode_size(ArrowOperatorHelper::<CodeRef>::arrow(&mut code.arrow())) as i32;
        if size > 0 {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<44>(
                            TraceLogger::shl_trace_ident(t.live(), TraceIdent { _empty: 0 }),
                            rt::literal(b"Existing opt code's inlined bytecode size: \0"),
                        ),
                        size,
                    );
                }
            }
        }
        size
    }

    pub unsafe fn can_inline_call(this: *mut Self) -> bool {
        // We stop inlining entirely if the small budget is exhausted.
        // Inlining decisions after that become bad if we stop inlining small
        // functions, but keep inlining large ones.
        !PriorityQueueMaglevCallSiteInfo::empty(
            Graph::inlineable_calls((*this).graph) as *const PriorityQueueMaglevCallSiteInfo
        ) && Graph::total_inlined_bytecode_size_small((*this).graph)
            < (*this).flags.max_inlined_bytecode_size_small_total
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearCallSiteKnaScope {
    pub call_site: *mut MaglevCallSiteInfo,
}

impl ClearCallSiteKnaScope {
    #[inline]
    pub unsafe fn new(call_site: *mut MaglevCallSiteInfo) -> Self { Self { call_site } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::reset_known_node_aspects(
            &raw mut (*(*this).call_site).caller_details.known_node_aspects,
            std::ptr::null_mut::<KnownNodeAspects>(),
        );
    }
}

impl rt::Destroy for ClearCallSiteKnaScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearCallSiteKnaScope) { ClearCallSiteKnaScope::destroy(this) }
}

impl MaglevInliner {
    pub unsafe fn inline_call_sites(this: *mut Self) -> bool {
        while !PriorityQueueMaglevCallSiteInfo::empty(
            Graph::inlineable_calls((*this).graph) as *const PriorityQueueMaglevCallSiteInfo
        ) {
            let call_site = Self::choose_next_call_site(this);
            let _clear_kna = rt::scoped(ClearCallSiteKnaScope::new(call_site));
            let shared = CallKnownJSFunction::shared_function_info((*call_site).generic_call_node);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<10>(
                            TraceLogger::shl::<f32>(
                                TraceLogger::shl_3::<__iom_t5>(
                                    TraceLogger::shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                                        TraceLogger::shl_3::<__iom_t6>(
                                            TraceLogger::shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(
                                                TraceLogger::shl_i8::<8>(
                                                    TraceLogger::shl_trace_try(t.live(), &{
                                                        let mut v = rt::room!(TraceTry);
                                                        v.shared = shared;
                                                        v
                                                    }),
                                                    rt::literal(b"Score: \0"),
                                                ),
                                                Some(right),
                                            ),
                                            setw(6),
                                        ),
                                        Some(fixed),
                                    ),
                                    setprecision_2(2),
                                ),
                                (*call_site).score,
                            ),
                            rt::literal(b", Node: n\0"),
                        ),
                        MaglevGraphLabeller::node_id(
                            Graph::graph_labeller((*this).graph),
                            &raw const (*(*call_site).generic_call_node).base.base,
                        ),
                    );
                }
            }
            let small_exhausted = Graph::total_inlined_bytecode_size_small((*this).graph)
                > (*this).flags.max_inlined_bytecode_size_small_total;
            if small_exhausted {
                // We stop inlining entirely if the small budget is exhausted.
                // Inlining decisions after that become bad if we stop inlining small
                // functions, but keep inlining large ones.
                MaglevCompilationInfo::set_could_not_inline_all_candidates(Graph::compilation_info((*this).graph));
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_4::<TraceColor>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<4>(
                                        TraceLogger::shl::<i32>(
                                            TraceLogger::shl_i8::<25>(
                                                TraceLogger::shl_4::<TraceColor>(
                                                    TraceLogger::shl_trace_ident(t.live(), TraceIdent { _empty: 0 }),
                                                    TraceColor::Red,
                                                ),
                                                rt::literal(b"Small budget exhausted (\0"),
                                            ),
                                            Graph::total_inlined_bytecode_size_small((*this).graph),
                                        ),
                                        rt::literal(b" > \0"),
                                    ),
                                    (*this).flags.max_inlined_bytecode_size_small_total,
                                ),
                                rt::literal(b")\0"),
                            ),
                            TraceColor::Reset,
                        );
                    }
                }
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_trace_skip(t.live(), &{
                            let mut v = rt::room!(TraceSkip);
                            v.shared = shared;
                            v
                        });
                    }
                }
                break;
            }
            let is_small = is_small_function(
                (*call_site).bytecode_length,
                (*call_site).caller_details.arguments,
                CallKnownJSFunction::use_repr_hints((*call_site).generic_call_node),
                &raw const (*this).flags,
            );
            if !is_small {
                let estimated_size =
                    (*call_site).bytecode_length.wrapping_add(Self::get_existing_inlined_size(this, call_site));
                if Graph::total_inlined_bytecode_size((*this).graph).wrapping_add(estimated_size)
                    > (*this).flags.max_inlined_bytecode_size_cumulative
                {
                    MaglevCompilationInfo::set_could_not_inline_all_candidates(Graph::compilation_info((*this).graph));
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl_4::<TraceColor>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<4>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<4>(
                                                    TraceLogger::shl::<i32>(
                                                        TraceLogger::shl_i8::<39>(
                                                            TraceLogger::shl_4::<TraceColor>(
                                                                TraceLogger::shl_trace_ident(
                                                                    t.live(),
                                                                    TraceIdent { _empty: 0 },
                                                                ),
                                                                TraceColor::Red,
                                                            ),
                                                            rt::literal(b"Main budget exhausted with candidate (\0"),
                                                        ),
                                                        Graph::total_inlined_bytecode_size((*this).graph),
                                                    ),
                                                    rt::literal(b" + \0"),
                                                ),
                                                estimated_size,
                                            ),
                                            rt::literal(b" > \0"),
                                        ),
                                        (*this).flags.max_inlined_bytecode_size_cumulative,
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                TraceColor::Reset,
                            );
                        }
                    }
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl_trace_skip(t.live(), &{
                                let mut v = rt::room!(TraceSkip);
                                v.shared = shared;
                                v
                            });
                        }
                    }
                    continue;
                }
            }
            let result = Self::build_inline_function(this, call_site, is_small);
            if matches!(result, InliningResult::Abort) {
                return false;
            }
            if matches!(result, InliningResult::Fail) {
                continue;
            }
            // Remove unreachable blocks if we have any.
            if Graph::may_have_unreachable_blocks((*this).graph) {
                Graph::remove_unreachable_blocks((*this).graph);
            }
            if Self::should_print_maglev_graph(this) {
                Self::print_maglev_graph(
                    this,
                    c"After inlining".as_ptr(),
                    OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
                        CallKnownJSFunction::shared_function_info((*call_site).generic_call_node),
                    ),
                );
            }
        }
        true
    }

    pub unsafe fn run_optimizer(this: *mut Self) {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct((*this).graph));
        rt::object!(
            kna_processor = RecomputeKnownNodeAspectsProcessor::construct((*this).graph, exception_handler_tracker)
        );
        rt::object!(
            optimizer =
                MaglevGraphOptimizer::construct((*this).graph, kna_processor, std::ptr::null_mut::<NodeRanges>())
        );
        let mut optimization_pass =
            GraphProcessor::<NodeMultiProcessorMaglevGraphOptimizer>::new_reachable_exception_handler_tracker(
                optimizer,
                exception_handler_tracker,
                kna_processor,
            );
        GraphProcessor::<NodeMultiProcessorMaglevGraphOptimizer>::process_graph_maglev_graph_optimizer(
            &raw mut optimization_pass,
            (*this).graph,
        );
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks((*this).graph) {
            Graph::remove_unreachable_blocks((*this).graph);
        }
        if Self::should_print_maglev_graph(this) {
            Self::print_maglev_graph(this, c"After optimization".as_ptr(), OptionalRef::<SharedFunctionInfoRef>::new());
        }
    }

    pub unsafe fn run(this: *mut Self) -> bool {
        if PriorityQueueMaglevCallSiteInfo::empty(
            Graph::inlineable_calls((*this).graph) as *const PriorityQueueMaglevCallSiteInfo
        ) {
            return true;
        }
        // Only the Turbolev pipeline runs the optimizer in a later phase.
        let always_run_optimizer = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph));
        let mut result = true;
        while Self::can_inline_call(this) {
            (*this).returned_constant_function = false;
            if !Self::inline_call_sites(this) {
                result = false;
                break;
            }
            if always_run_optimizer || (*this).returned_constant_function {
                Self::run_optimizer(this);
            }
        }
        // If inlining stopped early (e.g. when the small-function budget was
        // exhausted), release the remaining call sites' KnownNodeAspects back to the
        // compilation's KNAPool before subsequent optimizer passes.
        while !PriorityQueueMaglevCallSiteInfo::empty(
            Graph::inlineable_calls((*this).graph) as *const PriorityQueueMaglevCallSiteInfo
        ) {
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::reset_known_node_aspects(
                &raw mut (*Self::choose_next_call_site(this)).caller_details.known_node_aspects,
                std::ptr::null_mut::<KnownNodeAspects>(),
            );
        }
        if !result {
            return false;
        }
        // Clear conversion, identities and ReturnedValues uses from deopt frames.
        Graph::unwrap_deopt_frames((*this).graph);
        true
    }

    pub unsafe fn choose_next_call_site(this: *mut Self) -> *mut MaglevCallSiteInfo {
        let call_site = *PriorityQueueMaglevCallSiteInfo::top(
            Graph::inlineable_calls((*this).graph) as *const PriorityQueueMaglevCallSiteInfo
        );
        PriorityQueueMaglevCallSiteInfo::pop::<*mut *mut MaglevCallSiteInfo>(
            Graph::inlineable_calls((*this).graph) as *mut PriorityQueueMaglevCallSiteInfo
        );
        call_site
    }
}

pub unsafe fn is_matching_target(
    broker: *mut JSHeapBroker,
    function: *mut ValueNode,
    feedback_cell: FeedbackCellRef,
    shared: SharedFunctionInfoRef,
) -> bool {
    let fast_closure = NodeBase::try_cast::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>(
        &raw mut (*function).base.base,
    );
    if !fast_closure.is_null() {
        return ObjectRef::equals(&FastCreateClosure::feedback_cell(fast_closure).base.base, feedback_cell.base.base)
            && ObjectRef::equals(&FastCreateClosure::shared_function_info(fast_closure).base.base, shared.base.base);
    }
    let slow_closure = NodeBase::try_cast::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>(
        &raw mut (*function).base.base,
    );
    if !slow_closure.is_null() {
        return ObjectRef::equals(&CreateClosure::feedback_cell(slow_closure).base.base, feedback_cell.base.base)
            && ObjectRef::equals(&CreateClosure::shared_function_info(slow_closure).base.base, shared.base.base);
    }
    if is_constant_node(NodeBase::opcode(&raw const (*function).base.base)) {
        let constant = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
            &raw mut (*function).base.base,
        );
        return !constant.is_null()
            && ObjectRef::is_js_function(&HeapConstant::ref_(constant).base)
            && ObjectRef::equals(
                &JSFunctionRef::raw_feedback_cell(
                    &ObjectRef::as_js_function(&HeapConstant::ref_(constant).base),
                    broker,
                )
                .base
                .base,
                feedback_cell.base.base,
            )
            && ObjectRef::equals(
                &JSFunctionRef::shared(&ObjectRef::as_js_function(&HeapConstant::ref_(constant).base), broker)
                    .base
                    .base,
                shared.base.base,
            );
    }
    true
}

impl MaglevInliner {
    pub unsafe fn build_inline_function(
        this: *mut Self,
        call_site: *mut MaglevCallSiteInfo,
        is_small: bool,
    ) -> InliningResult {
        let mut call_node = (*call_site).generic_call_node;
        let call_block = NodeBase::owner(&raw const (*call_node).base.base);
        let caller_details = &raw mut (*call_site).caller_details;
        let caller_deopt_frame = (*caller_details).deopt_frame;
        let caller_unit = DeoptFrame::get_compilation_unit(caller_deopt_frame);
        let shared = CallKnownJSFunction::shared_function_info(call_node);
        if call_block.is_null() || BasicBlock::is_dead(call_block) {
            // The block containing the call is unreachable, and it was previously
            // removed. Do not try to inline the call.
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<46>(
                        TraceLogger::shl_trace_skip(t.live(), &{
                            let mut v = rt::room!(TraceSkip);
                            v.shared = shared;
                            v
                        }),
                        rt::literal(b"The block containing the call is unreachable.\0"),
                    );
                }
            }
            return InliningResult::Fail;
        }
        let function = ValueNode::unwrap(CallKnownJSFunction::target_input(call_node).node());
        if !is_matching_target(Self::broker(this), function, (*call_site).feedback_cell, shared) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<51>(
                        TraceLogger::shl_trace_skip(t.live(), &{
                            let mut v = rt::room!(TraceSkip);
                            v.shared = shared;
                            v
                        }),
                        rt::literal(b"Target does not match call site; truncating block.\0"),
                    );
                }
            }
            // The preceding CheckInstanceType / CheckValue in call_block will
            // unconditionally eager-deopt before reaching call_node, so call_node and
            // the remainder of call_block are unreachable.
            BasicBlock::truncate_at(call_block, call_node as *mut Node);
            BasicBlock::overwrite_control_with_abort(call_block, AbortReason::Unreachable);
            Graph::set_may_have_unreachable_blocks((*this).graph, true);
            return InliningResult::Done;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_trace_inline(t.live(), &{
                    let mut v = rt::room!(TraceInline);
                    v.shared = shared;
                    v
                });
            }
        }
        // Check if the catch block might become unreachable, ie, the call is the
        // only instance of a throwable node in this block to the same catch block.
        let call_exception_handler_info = NodeBase::exception_handler_info(&raw mut (*call_node).base.base);
        let mut catch_block_might_be_unreachable = false;
        if ExceptionHandlerInfo::has_exception_handler(call_exception_handler_info)
            && !ExceptionHandlerInfo::should_lazy_deopt(call_exception_handler_info)
        {
            let mut catch_block = ExceptionHandlerInfo::catch_block(call_exception_handler_info);
            catch_block_might_be_unreachable = true;
            BasicBlock::for_each_node_and_control::<MaglevInlinerBuildInlineFunctionClosure>(
                call_block,
                &mut MaglevInlinerBuildInlineFunctionClosure {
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
            Graph::set_may_have_unreachable_blocks((*this).graph, true);
        }
        // Truncate the basic block.
        rt::local!(
            ZoneVector<*mut Node>,
            rem_nodes_in_call_block = BasicBlock::split(call_block, call_node as *mut Node, Self::zone(this))
        );
        // Create a new compilation unit.
        let context = ValueNode::unwrap(CallKnownJSFunction::context_input(call_node).node());
        let inner_unit = MaglevCompilationUnit::new_inner(
            Self::zone(this),
            caller_unit,
            shared,
            (*call_site).feedback_cell,
            context,
            function,
        );
        let start_node_count = Graph::total_nodes((*this).graph);
        // This can be invalidated by a previous inlining and it was not propagated to
        // this node.
        // TODO(victorgomes): Check if we should maintain this. We could also clear
        // unstable maps here.
        KnownNodeAspects::mark_side_effects_require_invalidation(
            (*call_site).caller_details.known_node_aspects.arrow(),
        );
        // Create a new graph builder for the inlined function.
        let local_isolate = JSHeapBroker::local_isolate_or_isolate(Self::broker(this));
        rt::object!(
            inner_graph_builder = MaglevGraphBuilder::construct(
                local_isolate,
                inner_unit,
                (*this).graph,
                &raw mut (*call_site).caller_details
            )
        );
        // Make sure the arguments identities and conversions are unwrapped, so they
        // don't leak to the graph builder, nor to the interpreter frame state.
        for node in rt::each((*call_site).caller_details.arguments.begin(), (*call_site).caller_details.arguments.end())
        {
            *node = ValueNode::unwrap(*node);
        }
        // Update caller deopt frame with inlined arguments.
        (*caller_details).deopt_frame = MaglevGraphBuilder::add_inlined_arguments_to_deopt_frame(
            inner_graph_builder,
            caller_deopt_frame,
            inner_unit,
            CallKnownJSFunction::target_input(call_node).node(),
            (*call_site).caller_details.arguments,
        );
        // We truncate the graph to build the function in-place, preserving the
        // invariant that all jumps move forward (except JumpLoop).
        rt::object!(VectorBasicBlockPtrAllocator_2, saved_bb = Self::truncate_graph_at(this, call_block));
        let control_node = BasicBlock::reset_control_node(call_block);
        // Set the inner graph builder to build in the truncated call block.
        MaglevGraphBuilder::set_current_block(inner_graph_builder, call_block);
        // TODO(victorgomes): Fix use count. build_inline_function uses the nodes from
        // caller_details.arguments as input instead of the call_node inputs. But we
        // remove the uses from the call node_inputs when overwriting the returned
        // value.
        let result = MaglevGraphBuilder::build_inline_function(
            inner_graph_builder,
            DeoptFrame::get_source_position(caller_deopt_frame),
            context,
            function,
            ValueNode::unwrap(CallKnownJSFunction::new_target_input(call_node).node()),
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
        let generated_node_count = Graph::total_nodes((*this).graph).wrapping_sub(start_node_count);
        check_ge!(generated_node_count, 0, c"generated_node_count >= 0");
        let bytecode_length = (*call_site).bytecode_length;
        let is_small_graph = generated_node_count <= (*V8_FLAGS.p()).maglev_max_small_graph_size.to_i32();
        if is_small || is_small_graph {
            (*caller_details).is_small_function = true;
            Graph::add_inlined_bytecode_size_small((*this).graph, bytecode_length);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<6>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<25>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<11>(
                                            TraceLogger::shl_trace_ident(t.live(), TraceIdent { _empty: 0 }),
                                            rt::literal(b"Generated \0"),
                                        ),
                                        generated_node_count,
                                    ),
                                    rt::literal(b" nodes. small_budget += \0"),
                                ),
                                bytecode_length,
                            ),
                            rt::literal(b" ~~> \0"),
                        ),
                        Graph::total_inlined_bytecode_size_small((*this).graph),
                    );
                }
            }
        } else {
            Graph::add_inlined_bytecode_size((*this).graph, bytecode_length);
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_inlining
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<6>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<27>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<11>(
                                            TraceLogger::shl_trace_ident(t.live(), TraceIdent { _empty: 0 }),
                                            rt::literal(b"Generated \0"),
                                        ),
                                        generated_node_count,
                                    ),
                                    rt::literal(b" nodes. regular_budget += \0"),
                                ),
                                bytecode_length,
                            ),
                            rt::literal(b" ~~> \0"),
                        ),
                        Graph::total_inlined_bytecode_size((*this).graph),
                    );
                }
            }
        }
        if MaglevGraphBuilder::should_abort_compilation(inner_graph_builder) {
            return InliningResult::Abort;
        }
        if result.base.is_done_with_abort() {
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
                VectorBasicBlockPtrAllocator_2::begin(saved_bb).__i,
                VectorBasicBlockPtrAllocator_2::end(saved_bb).__i,
            ) {
                Graph::add((*this).graph, bb);
            }
            BasicBlock::remove_predecessor_following(call_block, control_node);
            // TODO(victorgomes): We probably don't need to iterate all the graph to
            // remove unreachable blocks, but only the successors of control_node in
            // saved_bbs.
            Graph::set_may_have_unreachable_blocks((*this).graph, true);
            return InliningResult::Done;
        }
        let returned_value = ValueNode::unwrap(result.base.value());
        let constant = ValueNode::try_get_constant(returned_value, Self::broker(this));
        if constant.to_bool() {
            if ObjectRef::is_js_function_(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut constant.arrow()) as *const ObjectRef
            ) {
                (*this).returned_constant_function = true;
            }
        }
        // Resume execution using the final block of the inner builder.
        // Add remaining nodes to the final block and use the control flow of the
        // old call block.
        let final_block: *mut BasicBlock = {
            rt::local!(t = ZoneVector::<*mut Node>::construct_copy(rem_nodes_in_call_block));
            MaglevGraphBuilder::finish_inlined_block_for_caller(inner_graph_builder, control_node, t)
        };
        // Update the predecessor of the successors of the {final_block}, that were
        // previously pointing to {call_block}.
        BasicBlock::for_each_successor::<MaglevInlinerBuildInlineFunctionClosure_2>(
            final_block,
            &mut MaglevInlinerBuildInlineFunctionClosure_2 { call_block, final_block },
        );
        // Restore the rest of the graph.
        for bb in rt::values(
            VectorBasicBlockPtrAllocator_2::begin(saved_bb).__i,
            VectorBasicBlockPtrAllocator_2::end(saved_bb).__i,
        ) {
            Graph::add((*this).graph, bb);
        }
        NodeBase::overwrite_with_return_value(&raw mut (*call_node).base.base, returned_value);
        InliningResult::Done
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInlinerBuildInlineFunctionClosure {
    pub call_node: *mut *mut CallKnownJSFunction,
    pub catch_block: *mut *mut BasicBlock,
    pub catch_block_might_be_unreachable: *mut bool,
}

impl MaglevInlinerBuildInlineFunctionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut NodeBase) {
        if node == &raw mut (**(*this).call_node).base.base {
            return;
        }
        if NodeBase::get_live_catch_block(node) == *(*this).catch_block {
            *(*this).catch_block_might_be_unreachable = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInlinerBuildInlineFunctionClosure_2 {
    pub call_block: *mut BasicBlock,
    pub final_block: *mut BasicBlock,
}

impl MaglevInlinerBuildInlineFunctionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, successor: *mut BasicBlock) {
        MaglevInliner::update_predecessors_of(successor, (*this).call_block, (*this).final_block);
    }
}

impl Call for MaglevInlinerBuildInlineFunctionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut NodeBase) { MaglevInlinerBuildInlineFunctionClosure::call(this, node) }
}

impl maglev_basic_block::Call for MaglevInlinerBuildInlineFunctionClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, successor: *mut BasicBlock) {
        MaglevInlinerBuildInlineFunctionClosure_2::call(this, successor)
    }
}

impl MaglevInliner {
    /// Truncates the graph at the given basic block `block`.  All blocks
    /// following `block` (exclusive) are removed from the graph and returned.
    /// `block` itself is removed from the graph and not returned.
    pub unsafe fn truncate_graph_at(ret: *mut VectorBasicBlockPtrAllocator_2, this: *mut Self, block: *mut BasicBlock) {
        // TODO(victorgomes): Consider using a linked list of basic blocks in Maglev
        // instead of a vector.
        let it = find_ptr::<*mut *mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph)),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph)),
            &raw const block,
        );
        let _cmp =
            cmp_ne_impl_ptr_2::<*mut BasicBlock>(it, ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph)));
        rt::check!(_cmp, v8_fatal, c"it != graph_->blocks().end()");
        let index =
            distance::<*mut *mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph)), it)
                as usize;
        VectorBasicBlockPtrAllocator_2::construct_with_first_first::<*mut *mut BasicBlock, *mut *mut BasicBlock>(
            ret,
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph)).add(index).add(1),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph)),
        );
        let _saved_bb = rt::guard(ret);
        ZoneVector::<*mut BasicBlock>::resize(Graph::blocks((*this).graph), index);
        core::mem::forget(_saved_bb);
    }

    pub unsafe fn get_code_tracer(this: *const Self) -> *mut CodeTracer {
        Isolate::get_code_tracer(JSHeapBroker::isolate(Graph::broker((*this).graph)))
    }

    pub unsafe fn print_maglev_graph(this: *mut Self, msg: *const i8, ref_: OptionalRef<SharedFunctionInfoRef>) {
        if MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph)) {
            let code_tracer = Self::get_code_tracer(this);
            rt::object!(tracing_scope = StreamScope::construct(code_tracer));
            print_str(
                print_str(print_str(StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()), msg),
                c" ".as_ptr(),
            );
            if ref_.to_bool() {
                print_object_ref(StreamScope::stream(tracing_scope), ref_.deref().base.base);
            }
            basic_ostream::shl(print_str(StreamScope::stream(tracing_scope), c"-----".as_ptr()), Some(endl));
            print_graph(StreamScope::stream(tracing_scope), (*this).graph, MaglevPhase::Inlining);
        } else {
            // TODO(victorgomes): port maglev printing to use the code tracer?
            print_str(print_str(print_str(cout.p(), c"\n----- ".as_ptr()), msg), c" ".as_ptr());
            if ref_.to_bool() {
                print_object_ref(cout.p(), ref_.deref().base.base);
            }
            basic_ostream::shl(print_str(cout.p(), c"-----".as_ptr()), Some(endl));
            print_graph(cout.p(), (*this).graph, MaglevPhase::Inlining);
        }
    }

    pub unsafe fn update_predecessors_of(
        block: *mut BasicBlock,
        prev_pred: *mut BasicBlock,
        new_pred: *mut BasicBlock,
    ) {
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

pub trait Process<T>: Sized {
    unsafe fn process(this: *mut Self, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

impl ReturnedValueRepresentationSelector {
    pub unsafe fn process_returned_value(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !ValueNode::is_used(&raw const (*node).base.base) {
            return ProcessResult::Remove;
        }
        // TODO(victorgomes): Use KNA to create better conversion nodes?
        let input = ValueNode::unwrap_identities(NodeBase::input(&raw mut (*node).base.base.base.base, 0).node());
        match ValueNode::value_representation(input) {
            ValueRepresentation::Int32 => {
                Int32ToNumber::set_mode(
                    NodeBase::overwrite_with_int32_to_number(&raw mut (*node).base.base.base.base),
                    NumberConversionMode::CanonicalizeSmi,
                );
            }
            ValueRepresentation::Uint32 => {
                NodeBase::overwrite_with_uint32_to_number(&raw mut (*node).base.base.base.base);
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with_float64_to_tagged(&raw mut (*node).base.base.base.base);
                // Note: it's important to use CanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                Float64ToTagged::set_mode(
                    NodeBase::cast::<Float64ToTagged>(&raw mut (*node).base.base.base.base),
                    NumberConversionMode::CanonicalizeSmi,
                );
            }
            ValueRepresentation::HoleyFloat64 => {
                NodeBase::overwrite_with_holey_float64_to_tagged(&raw mut (*node).base.base.base.base);
                // Note: it's important to use CanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                HoleyFloat64ToTagged::set_mode(
                    NodeBase::cast::<HoleyFloat64ToTagged>(&raw mut (*node).base.base.base.base),
                    NumberConversionMode::CanonicalizeSmi,
                );
            }
            ValueRepresentation::IntPtr => {
                NodeBase::overwrite_with_int_ptr_to_number(&raw mut (*node).base.base.base.base);
            }
            ValueRepresentation::Tagged | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
        ProcessResult::Revisit
    }
}

impl Process<ReturnedValue> for ReturnedValueRepresentationSelector {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ReturnedValue, state: *const ProcessingState) -> ProcessResult {
        ReturnedValueRepresentationSelector::process_returned_value(this, node, state)
    }
}
