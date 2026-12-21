// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-inlining.cc, src/maglev/maglev-inlining.h

use crate::imports::cout;
use crate::lib::algorithm::find;
use crate::lib::iomanip::{setprecision_2, setw};
use crate::lib::ios::{fixed_plain, ios_base, right_plain};
use crate::lib::iterator::distance;
use crate::lib::memory::allocator;
use crate::lib::ostream::print_str;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_ge, check_ne, unreachable};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::heap_refs::{
    FeedbackCellRef, OptionalSharedFunctionInfoRef, SharedFunctionInfoRef, print_object_ref,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::CompilationFlags;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, MaglevCallSiteInfoCompare};
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::print_graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, NodeMultiProcessor3, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_ir::{
    CreateClosure, FastCreateClosure, Float64ToTagged, HeapConstant, HoleyFloat64ToTagged, Int32ToNumber,
    IntPtrToNumber, Node, NodeBase, NumberConversionMode, ReturnedValue, Uint32ToNumber, ValueNode,
    ValueRepresentation, is_constant_node,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::is_small_function;
use crate::src::maglev::maglev_tracer::{
    TraceColor, TraceIdent, TraceInline, TraceLogger, TraceSkip, TraceTry, Tracer, trace_inlining,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevInliner {
    pub graph: Ptr<Graph>,
    pub tracer: Tracer,
    pub flags: CompilationFlags,
    pub returned_constant_function: bool,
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
    pub unsafe fn new(graph: Ptr<Graph>) -> Self {
        Self {
            graph,
            tracer: Tracer::new(graph.compilation_info()),
            flags: *graph.compilation_info().flags(),
            returned_constant_function: false,
        }
    }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.graph.broker() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }

    #[inline]
    pub unsafe fn is_tracing_enabled(&self) -> bool { self.graph.is_tracing_enabled() }

    #[inline]
    pub unsafe fn should_print_maglev_graph(&self) -> bool {
        if self.graph.compilation_info().is_turbolev() {
            return V8_FLAGS.trace_turbo_graph.to_value() || V8_FLAGS.print_turbolev_frontend.to_value();
        }
        V8_FLAGS.print_maglev_graphs.to_value() && self.is_tracing_enabled()
    }
}

impl MaglevCallSiteInfoCompare {
    pub unsafe fn call(&self, info1: Ptr<MaglevCallSiteInfo>, info2: Ptr<MaglevCallSiteInfo>) -> bool {
        info1.score < info2.score
    }
}

impl MaglevInliner {
    pub unsafe fn get_existing_inlined_size(&self, call_site: Ptr<MaglevCallSiteInfo>) -> i32 {
        let call_node = call_site.generic_call_node;
        if !call_node.is_target_input_constant() {
            return 0;
        }
        let target_node = call_node.target_input().node();
        let constant = target_node.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
        if constant.is_null() {
            return 0;
        }
        let ref_ = constant.ref_();
        if !ref_.is_js_function() {
            return 0;
        }
        let function = ref_.as_js_function();
        let code = function.code(self.broker());
        if !code.to_bool() {
            return 0;
        }
        let size = Ptr::to(&mut code.arrow()).arrow().get_inlined_bytecode_size() as i32;
        if size > 0 {
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_ident(TraceIdent { _empty: 0 })
                    .shl_i8::<44>(Ptr::new(rt::literal(b"Existing opt code's inlined bytecode size: \0")))
                    .shl(size);
            }
        }
        size
    }

    pub unsafe fn can_inline_call(&self) -> bool {
        // We stop inlining entirely if the small budget is exhausted.
        // Inlining decisions after that become bad if we stop inlining small
        // functions, but keep inlining large ones.
        !self.graph.inlineable_calls().empty()
            && self.graph.total_inlined_bytecode_size_small() < self.flags.max_inlined_bytecode_size_small_total
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearCallSiteKnaScope {
    pub call_site: Ptr<MaglevCallSiteInfo>,
}

impl ClearCallSiteKnaScope {
    #[inline]
    pub unsafe fn new(call_site: Ptr<MaglevCallSiteInfo>) -> Self { Self { call_site } }

    #[inline]
    pub unsafe fn destroy(&self) { self.call_site.caller_details.known_node_aspects.reset(Ptr::null()); }
}

impl rt::Destroy for ClearCallSiteKnaScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearCallSiteKnaScope) { ClearCallSiteKnaScope::destroy(&*this) }
}

impl MaglevInliner {
    pub unsafe fn inline_call_sites(&self) -> bool {
        rt::dcheck!(self.can_inline_call());
        while !self.graph.inlineable_calls().empty() {
            let call_site = self.choose_next_call_site();
            let _clear_kna = rt::scoped(ClearCallSiteKnaScope::new(call_site));
            let shared = call_site.generic_call_node.shared_function_info();
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_try(Ptr::to(&mut {
                    let mut v = rt::room!(TraceTry);
                    v.shared = shared;
                    v
                }))
                .shl_i8::<8>(Ptr::new(rt::literal(b"Score: \0")))
                .shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(Some(right_plain))
                .shl_4(setw(6))
                .shl::<Option<unsafe fn(*mut ios_base) -> *mut ios_base>>(Some(fixed_plain))
                .shl_4(setprecision_2(2))
                .shl(call_site.score)
                .shl_i8::<10>(Ptr::new(rt::literal(b", Node: n\0")))
                .shl(self.graph.graph_labeller().node_id(call_site.generic_call_node.base.base.p()));
            }
            let small_exhausted =
                self.graph.total_inlined_bytecode_size_small() > self.flags.max_inlined_bytecode_size_small_total;
            if small_exhausted {
                // We stop inlining entirely if the small budget is exhausted.
                // Inlining decisions after that become bad if we stop inlining small
                // functions, but keep inlining large ones.
                self.graph.compilation_info().set_could_not_inline_all_candidates();
                if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_trace_ident(TraceIdent { _empty: 0 })
                        .shl_2(TraceColor::Red)
                        .shl_i8::<25>(Ptr::new(rt::literal(b"Small budget exhausted (\0")))
                        .shl(self.graph.total_inlined_bytecode_size_small())
                        .shl_i8::<4>(Ptr::new(rt::literal(b" > \0")))
                        .shl(self.flags.max_inlined_bytecode_size_small_total)
                        .shl_i8::<2>(Ptr::new(rt::literal(b")\0")))
                        .shl_2(TraceColor::Reset);
                }
                trace_inlining!(
                    self,
                    Ptr::to(&mut {
                        let mut v = rt::room!(TraceSkip);
                        v.shared = shared;
                        v
                    })
                );
                break;
            }
            let is_small = is_small_function(
                call_site.bytecode_length,
                call_site.caller_details.arguments,
                call_site.generic_call_node.use_repr_hints(),
                self.flags.p(),
            );
            if !is_small {
                let estimated_size = call_site.bytecode_length.wrapping_add(self.get_existing_inlined_size(call_site));
                // The larger a function is, the more often it has to be called.
                let call_frequency = call_site.caller_details.call_frequency;
                if (call_frequency as f64) < self.flags.min_inlining_frequency_per_byte * estimated_size as f64 {
                    if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_trace_ident(TraceIdent { _empty: 0 })
                            .shl_2(TraceColor::Red)
                            .shl_i8::<17>(Ptr::new(rt::literal(b"Call frequency (\0")))
                            .shl(call_frequency)
                            .shl_i8::<21>(Ptr::new(rt::literal(b") too low for size (\0")))
                            .shl(estimated_size)
                            .shl_i8::<2>(Ptr::new(rt::literal(b")\0")))
                            .shl_2(TraceColor::Reset);
                    }
                    trace_inlining!(
                        self,
                        Ptr::to(&mut {
                            let mut v = rt::room!(TraceSkip);
                            v.shared = shared;
                            v
                        })
                    );
                    continue;
                }
                if self.graph.total_inlined_bytecode_size().wrapping_add(estimated_size)
                    > self.flags.max_inlined_bytecode_size_cumulative
                {
                    self.graph.compilation_info().set_could_not_inline_all_candidates();
                    if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_trace_ident(TraceIdent { _empty: 0 })
                            .shl_2(TraceColor::Red)
                            .shl_i8::<39>(Ptr::new(rt::literal(b"Main budget exhausted with candidate (\0")))
                            .shl(self.graph.total_inlined_bytecode_size())
                            .shl_i8::<4>(Ptr::new(rt::literal(b" + \0")))
                            .shl(estimated_size)
                            .shl_i8::<4>(Ptr::new(rt::literal(b" > \0")))
                            .shl(self.flags.max_inlined_bytecode_size_cumulative)
                            .shl_i8::<2>(Ptr::new(rt::literal(b")\0")))
                            .shl_2(TraceColor::Reset);
                    }
                    trace_inlining!(
                        self,
                        Ptr::to(&mut {
                            let mut v = rt::room!(TraceSkip);
                            v.shared = shared;
                            v
                        })
                    );
                    continue;
                }
            }
            let result = self.build_inline_function(call_site, is_small);
            if matches!(result, InliningResult::Abort) {
                return false;
            }
            if matches!(result, InliningResult::Fail) {
                continue;
            }
            rt::dcheck!(matches!(result, InliningResult::Done));
            // Remove unreachable blocks if we have any.
            if self.graph.may_have_unreachable_blocks() {
                self.graph.remove_unreachable_blocks();
            }
            if self.should_print_maglev_graph() {
                self.print_maglev_graph(
                    c"After inlining".p(),
                    OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
                        call_site.generic_call_node.shared_function_info(),
                    ),
                );
            }
        }
        true
    }

    pub unsafe fn run_optimizer(&self) {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct(self.graph));
        rt::object!(
            kna_processor = RecomputeKnownNodeAspectsProcessor::construct(self.graph, exception_handler_tracker)
        );
        rt::object!(optimizer = MaglevGraphOptimizer::construct(self.graph, kna_processor, Ptr::null()));
        let optimization_pass = GraphProcessor::<
            NodeMultiProcessor3<
                Ptr<MaglevGraphOptimizer>,
                Ptr<ReachableExceptionHandlerTracker>,
                Ptr<RecomputeKnownNodeAspectsProcessor>,
            >,
        >::new_2(optimizer, exception_handler_tracker, kna_processor);
        optimization_pass.process_graph(self.graph);
        // Remove unreachable blocks if we have any.
        if self.graph.may_have_unreachable_blocks() {
            self.graph.remove_unreachable_blocks();
        }
        if self.should_print_maglev_graph() {
            self.print_maglev_graph(c"After optimization".p(), OptionalSharedFunctionInfoRef::new());
        }
    }

    pub unsafe fn run(&self) -> bool {
        if self.graph.inlineable_calls().empty() {
            return true;
        }
        // Only the Turbolev pipeline runs the optimizer in a later phase.
        let always_run_optimizer = !self.graph.compilation_info().is_turbolev();
        let mut result = true;
        while self.can_inline_call() {
            self.m().returned_constant_function = false;
            if !self.inline_call_sites() {
                result = false;
                break;
            }
            if always_run_optimizer || self.returned_constant_function {
                self.run_optimizer();
            }
        }
        // If inlining stopped early (e.g. when the small-function budget was
        // exhausted), release the remaining call sites' KnownNodeAspects back to the
        // compilation's KNAPool before subsequent optimizer passes.
        while !self.graph.inlineable_calls().empty() {
            self.choose_next_call_site().caller_details.known_node_aspects.reset(Ptr::null());
        }
        if !result {
            return false;
        }
        // Clear conversion, identities and ReturnedValues uses from deopt frames.
        self.graph.unwrap_deopt_frames();
        true
    }

    pub unsafe fn choose_next_call_site(&self) -> Ptr<MaglevCallSiteInfo> {
        let call_site = *self.graph.inlineable_calls().top();
        self.graph.inlineable_calls().pop();
        call_site
    }
}

pub unsafe fn is_matching_target(
    broker: Ptr<JSHeapBroker>,
    function: Ptr<ValueNode>,
    feedback_cell: FeedbackCellRef,
    shared: SharedFunctionInfoRef,
) -> bool {
    let fast_closure = function.try_cast_mut::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>();
    if !fast_closure.is_null() {
        return fast_closure.feedback_cell().equals(feedback_cell.base.base)
            && fast_closure.shared_function_info().equals(shared.base.base);
    }
    let slow_closure = function.try_cast_mut::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>();
    if !slow_closure.is_null() {
        return slow_closure.feedback_cell().equals(feedback_cell.base.base)
            && slow_closure.shared_function_info().equals(shared.base.base);
    }
    if is_constant_node(function.opcode()) {
        let constant = function.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
        return !constant.is_null()
            && constant.ref_().is_js_function()
            && constant.ref_().as_js_function().raw_feedback_cell(broker).equals(feedback_cell.base.base)
            && constant.ref_().as_js_function().shared(broker).equals(shared.base.base);
    }
    true
}

impl MaglevInliner {
    pub unsafe fn build_inline_function(&self, call_site: Ptr<MaglevCallSiteInfo>, is_small: bool) -> InliningResult {
        let call_node = call_site.generic_call_node;
        let call_block = call_node.owner();
        let caller_details = call_site.caller_details.p();
        let caller_deopt_frame = caller_details.deopt_frame;
        let caller_unit = caller_deopt_frame.get_compilation_unit();
        let shared = call_node.shared_function_info();
        if call_block.is_null() || call_block.is_dead() {
            // The block containing the call is unreachable, and it was previously
            // removed. Do not try to inline the call.
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_skip(Ptr::to(&mut {
                    let mut v = rt::room!(TraceSkip);
                    v.shared = shared;
                    v
                }))
                .shl_i8::<46>(Ptr::new(rt::literal(b"The block containing the call is unreachable.\0")));
            }
            return InliningResult::Fail;
        }
        let function = call_node.target_input().node().unwrap();
        if !is_matching_target(self.broker(), function, call_site.feedback_cell, shared) {
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_skip(Ptr::to(&mut {
                    let mut v = rt::room!(TraceSkip);
                    v.shared = shared;
                    v
                }))
                .shl_i8::<51>(Ptr::new(rt::literal(b"Target does not match call site; truncating block.\0")));
            }
            // The preceding CheckInstanceType / CheckValue in call_block will
            // unconditionally eager-deopt before reaching call_node, so call_node and
            // the remainder of call_block are unreachable.
            call_block.truncate_at(call_node.cast());
            call_block.overwrite_control_with_abort(AbortReason::Unreachable);
            self.graph.set_may_have_unreachable_blocks(true);
            return InliningResult::Done;
        }
        if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_trace_inline(Ptr::to(&mut {
                let mut v = rt::room!(TraceInline);
                v.shared = shared;
                v
            }));
        }
        // Check if the catch block might become unreachable, ie, the call is the
        // only instance of a throwable node in this block to the same catch block.
        let call_exception_handler_info = call_node.exception_handler_info_mut();
        let mut catch_block_might_be_unreachable = false;
        if call_exception_handler_info.has_exception_handler() && !call_exception_handler_info.should_lazy_deopt() {
            let catch_block = call_exception_handler_info.catch_block();
            catch_block_might_be_unreachable = true;
            call_block.for_each_node_and_control({
                let catch_block_might_be_unreachable = catch_block_might_be_unreachable.p();
                move |node: Ptr<NodeBase>| {
                    if node == call_node.base.base.p() {
                        return;
                    }
                    if node.get_live_catch_block() == catch_block {
                        *catch_block_might_be_unreachable.m() = false;
                    }
                }
            });
        }
        // Remove unreachable catch block if no throwable nodes were added during
        // inlining.
        // TODO(victorgomes): Improve this: track if we didnt indeed add a throwable
        // node.
        if catch_block_might_be_unreachable {
            self.graph.set_may_have_unreachable_blocks(true);
        }
        // Truncate the basic block.
        rt::local!(ZoneVector<Ptr<Node>>, rem_nodes_in_call_block = call_block.split(call_node.cast(), self.zone()));
        // Create a new compilation unit.
        let context = call_node.context_input().node().unwrap();
        let inner_unit = MaglevCompilationUnit::new_inner(
            self.zone(),
            caller_unit,
            shared,
            call_site.feedback_cell,
            context,
            function,
        );
        let start_node_count = self.graph.total_nodes();
        // This can be invalidated by a previous inlining and it was not propagated to
        // this node.
        // TODO(victorgomes): Check if we should maintain this. We could also clear
        // unstable maps here.
        call_site.caller_details.known_node_aspects.mark_side_effects_require_invalidation();
        // Create a new graph builder for the inlined function.
        let local_isolate = self.broker().local_isolate_or_isolate();
        rt::object!(
            inner_graph_builder =
                MaglevGraphBuilder::construct(local_isolate, inner_unit, self.graph, call_site.caller_details.p())
        );
        // Make sure the arguments identities and conversions are unwrapped, so they
        // don't leak to the graph builder, nor to the interpreter frame state.
        for node in rt::each(call_site.caller_details.arguments.begin(), call_site.caller_details.arguments.end()) {
            *node.m() = (*node).unwrap();
        }
        // Update caller deopt frame with inlined arguments.
        caller_details.m().deopt_frame = inner_graph_builder.add_inlined_arguments_to_deopt_frame(
            caller_deopt_frame,
            inner_unit,
            call_node.target_input().node(),
            call_site.caller_details.arguments,
        );
        // We truncate the graph to build the function in-place, preserving the
        // invariant that all jumps move forward (except JumpLoop).
        rt::object!(vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>, saved_bb = self.truncate_graph_at(call_block));
        let control_node = call_block.reset_control_node();
        // Set the inner graph builder to build in the truncated call block.
        inner_graph_builder.set_current_block(call_block);
        // TODO(victorgomes): Fix use count. build_inline_function uses the nodes from
        // caller_details.arguments as input instead of the call_node inputs. But we
        // remove the uses from the call node_inputs when overwriting the returned
        // value.
        let result = inner_graph_builder.build_inline_function(
            caller_deopt_frame.get_source_position(),
            context,
            function,
            call_node.new_target_input().node().unwrap(),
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
        let generated_node_count = self.graph.total_nodes().wrapping_sub(start_node_count);
        check_ge!(generated_node_count, 0, c"generated_node_count >= 0");
        let bytecode_length = call_site.bytecode_length;
        let is_small_graph = generated_node_count <= V8_FLAGS.maglev_max_small_graph_size.to_value();
        if is_small || is_small_graph {
            caller_details.m().is_small_function = true;
            self.graph.add_inlined_bytecode_size_small(bytecode_length);
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_ident(TraceIdent { _empty: 0 })
                    .shl_i8::<11>(Ptr::new(rt::literal(b"Generated \0")))
                    .shl(generated_node_count)
                    .shl_i8::<25>(Ptr::new(rt::literal(b" nodes. small_budget += \0")))
                    .shl(bytecode_length)
                    .shl_i8::<6>(Ptr::new(rt::literal(b" ~~> \0")))
                    .shl(self.graph.total_inlined_bytecode_size_small());
            }
        } else {
            self.graph.add_inlined_bytecode_size(bytecode_length);
            if self.tracer.info().flags().trace_inlining && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_trace_ident(TraceIdent { _empty: 0 })
                    .shl_i8::<11>(Ptr::new(rt::literal(b"Generated \0")))
                    .shl(generated_node_count)
                    .shl_i8::<27>(Ptr::new(rt::literal(b" nodes. regular_budget += \0")))
                    .shl(bytecode_length)
                    .shl_i8::<6>(Ptr::new(rt::literal(b" ~~> \0")))
                    .shl(self.graph.total_inlined_bytecode_size());
            }
        }
        if inner_graph_builder.should_abort_compilation() {
            return InliningResult::Abort;
        }
        if result.is_done_with_abort() {
            // Since the rest of the block is dead, these nodes don't belong
            // to any basic block anymore.
            for node in rt::values(rem_nodes_in_call_block.begin_mut(), rem_nodes_in_call_block.end_mut()) {
                if node.is_null() {
                    continue;
                }
                node.set_owner(Ptr::null());
            }
            // Restore the rest of the graph.
            for bb in rt::values(saved_bb.begin_mut().__i, saved_bb.end_mut().__i) {
                (*self.graph).add(bb);
            }
            call_block.remove_predecessor_following(control_node);
            // TODO(victorgomes): We probably don't need to iterate all the graph to
            // remove unreachable blocks, but only the successors of control_node in
            // saved_bbs.
            self.graph.set_may_have_unreachable_blocks(true);
            return InliningResult::Done;
        }
        rt::dcheck!(result.base.is_done_with_value());
        let returned_value = result.value().unwrap();
        let constant = returned_value.try_get_constant(self.broker());
        if constant.to_bool() {
            if Ptr::to(&mut constant.arrow()).arrow().is_js_function_() {
                self.m().returned_constant_function = true;
            }
        }
        // Resume execution using the final block of the inner builder.
        // Add remaining nodes to the final block and use the control flow of the
        // old call block.
        let final_block: Ptr<BasicBlock> = {
            rt::local!(t, ZoneVector<Ptr<Node>>);
            inner_graph_builder.finish_inlined_block_for_caller(control_node, {
                t.construct_copy(rem_nodes_in_call_block);
                t
            })
        };
        rt::dcheck!(!final_block.is_null());
        // Update the predecessor of the successors of the {final_block}, that were
        // previously pointing to {call_block}.
        final_block.for_each_successor(move |successor: Ptr<BasicBlock>| {
            Self::update_predecessors_of(successor, call_block, final_block);
        });
        // Restore the rest of the graph.
        for bb in rt::values(saved_bb.begin_mut().__i, saved_bb.end_mut().__i) {
            (*self.graph).add(bb);
        }
        call_node.overwrite_with_return_value(returned_value);
        InliningResult::Done
    }

    /// Truncates the graph at the given basic block `block`.  All blocks
    /// following `block` (exclusive) are removed from the graph and returned.
    /// `block` itself is removed from the graph and not returned.
    pub unsafe fn truncate_graph_at(
        &self,
        ret: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
        block: Ptr<BasicBlock>,
    ) {
        // TODO(victorgomes): Consider using a linked list of basic blocks in Maglev
        // instead of a vector.
        let it =
            find::<_, _, *mut BasicBlock>(self.graph.blocks().begin_mut(), self.graph.blocks().end_mut(), block.p());
        check_ne!(it, self.graph.blocks().end_mut(), c"it != graph_->blocks().end()");
        let index = distance(self.graph.blocks().begin_mut(), it) as usize;
        *ret.m() =
            vector::with_first_first(self.graph.blocks().begin_mut().add(index).add(1), self.graph.blocks().end_mut());
        let _saved_bb = rt::guard(ret);
        self.graph.blocks().resize_usize(index);
        core::mem::forget(_saved_bb);
    }

    pub unsafe fn get_code_tracer(&self) -> Ptr<CodeTracer> { self.graph.broker().isolate().get_code_tracer() }

    pub unsafe fn print_maglev_graph(&self, msg: Ptr<i8>, ref_: OptionalSharedFunctionInfoRef) {
        if self.graph.compilation_info().is_turbolev() {
            let code_tracer = self.get_code_tracer();
            rt::object!(tracing_scope = StreamScope::construct(code_tracer));
            print_str(print_str(print_str(tracing_scope.stream(), c"\n----- ".p()), msg), c" ".p());
            if ref_.to_bool() {
                print_object_ref(tracing_scope.stream(), ref_.deref().base.base);
            }
            print_str(tracing_scope.stream(), c"-----".p()).shl(Some(endl_plain));
            print_graph(tracing_scope.stream(), self.graph, MaglevPhase::Inlining);
        } else {
            // TODO(victorgomes): port maglev printing to use the code tracer?
            print_str(print_str(print_str(cout.p(), c"\n----- ".p()), msg), c" ".p());
            if ref_.to_bool() {
                print_object_ref(cout.p(), ref_.deref().base.base);
            }
            print_str(cout.p(), c"-----".p()).shl(Some(endl_plain));
            print_graph(cout.p(), self.graph, MaglevPhase::Inlining);
        }
    }

    pub unsafe fn update_predecessors_of(
        block: Ptr<BasicBlock>,
        prev_pred: Ptr<BasicBlock>,
        new_pred: Ptr<BasicBlock>,
    ) {
        if !block.has_state() {
            rt::dcheck!(block.predecessor() == prev_pred);
            block.set_predecessor(new_pred);
            return;
        }
        let predecessor_id = block.get_predecessor_index(prev_pred);
        if predecessor_id >= 0 {
            block.state().set_predecessor_at(predecessor_id, new_pred);
        }
    }
}

impl ReturnedValueRepresentationSelector {
    pub unsafe fn process_returned_value(
        &self,
        node: Ptr<ReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if !node.is_used() {
            return ProcessResult::Remove;
        }
        // TODO(victorgomes): Use KNA to create better conversion nodes?
        let input = node.input_mut(0).node().unwrap_identities_mut();
        match input.value_representation() {
            ValueRepresentation::Int32 => {
                node.overwrite_with::<Int32ToNumber, { NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }, Int32ToNumber>()
                    .set_mode(NumberConversionMode::CanonicalizeSmi);
            }
            ValueRepresentation::Uint32 => {
                node.overwrite_with::<Uint32ToNumber, { NodeBase::OPCODE_OF_UINT32_TO_NUMBER as u16 }, Uint32ToNumber>(
                );
            }
            ValueRepresentation::Float64 => {
                node.overwrite_with::<Float64ToTagged, { NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 }, Float64ToTagged>();
                // Note: it's important to use CanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                (*node).cast_mut::<Float64ToTagged>().set_mode(NumberConversionMode::CanonicalizeSmi);
            }
            ValueRepresentation::HoleyFloat64 => {
                node.overwrite_with::<HoleyFloat64ToTagged, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 }, HoleyFloat64ToTagged>();
                // Note: it's important to use CanonicalizeSmi here so that CheckSmis can
                // be replaced by CheckSmiSizedInt32 while having the guarantee that
                // re-tagged version of this node will indeed be Smis (and not Smi-sized
                // HeapNumbers).
                (*node).cast_mut::<HoleyFloat64ToTagged>().set_mode(NumberConversionMode::CanonicalizeSmi);
            }
            ValueRepresentation::IntPtr => {
                node.overwrite_with::<IntPtrToNumber, { NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER as u16 }, IntPtrToNumber>();
            }
            ValueRepresentation::Tagged | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
        ProcessResult::Revisit
    }
}
