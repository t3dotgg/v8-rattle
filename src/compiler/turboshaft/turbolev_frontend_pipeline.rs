// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-frontend-pipeline.cc, src/compiler/turboshaft/turbolev-frontend-pipeline.h

use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::imports::strcmp;
use crate::lib::algorithm::transform_i8;
use crate::lib::ctype::tolower;
use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::{defaultfloat_plain, fixed_plain, ios, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_string_copy, string};
use crate::lib::string_view::string_view;
use crate::src::base::logging::v8_fatal;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::node_origin_table::NodeOriginTablePhaseScope;
use crate::src::compiler::pipeline_statistics::PhaseScope;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::algorithm::remove_if_i8;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::code_tracer::StreamScope;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_phase;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::{Graph, InliningTreeDebugInfo};
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::print_graph;
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor, GraphProcessor, GraphProcessorMaglevGraphOptimizer, NodeMultiProcessor,
    NodeMultiProcessorMaglevGraphOptimizer,
};
use crate::src::maglev::maglev_graph_serializer::print_maglev_graph_as_json;
use crate::src::maglev::maglev_inlining::{MaglevInliner, ReturnedValueRepresentationSelector};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler;
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    AnyUseMarkingProcessor, BoundsCheckEliminationProcessor, CommonSubexpressionEliminationProcessor,
    DeadNodeSweepingProcessor, ReachableExceptionHandlerTracker, RecomputePhiUseHintsProcessor, SmiSizeCheckEliminator,
};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
use crate::src::maglev::maglev_truncation::{PropagateTruncationProcessor, TruncationProcessor};
use crate::src::maglev::turbolev_branch_threading::BranchThreader;
use crate::src::maglev::turbolev_escape_analysis::EscapeAnalysis;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::tagged_impl::print_with_os;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevFrontendPipeline {
    pub data: Ptr<PipelineData>,
    pub compilation_info: unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
    pub graph: Ptr<Graph>,
}

impl TurbolevFrontendPipeline {
    #[inline]
    pub unsafe fn destroy(&self) { self.compilation_info.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.compilation_info.graph_labeller() }

    #[inline]
    pub unsafe fn should_print_maglev_graph(&self, phase: optional_2<MaglevPhase>) -> bool {
        if !self.data.info().trace_turbo_graph() && !V8_FLAGS.print_turbolev_frontend.to_value() {
            return false;
        }
        if phase.has_value() && !self.turbolev_phase_matches_filter(*phase.value_mut()) {
            return false;
        }
        true
    }
}

impl rt::Destroy for TurbolevFrontendPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurbolevFrontendPipeline) { TurbolevFrontendPipeline::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhaseResult {
    Continue,
    Abort,
}

#[inline]
pub unsafe fn phase_result_from_bool(success: bool) -> PhaseResult {
    if success { PhaseResult::Continue } else { PhaseResult::Abort }
}

pub unsafe fn normalize_phase_name(ret: Ptr<string>, str_: Ptr<string>) {
    str_.erase_with_last(
        __wrap_iter::from_ptr(remove_if_i8(str_.begin_mut(), str_.end_mut(), |c: i8| {
            c as u8 == b'-' || c as u8 == b' '
        })),
        __wrap_iter::from_ptr(str_.end_mut()),
    );
    transform_i8(str_.begin_mut(), str_.end_mut(), str_.begin_mut(), |c: u8| tolower(c as i32));
    *ret.m() = string::new_move(str_);
}

impl TurbolevFrontendPipeline {
    pub unsafe fn turbolev_phase_matches_filter(&self, phase: MaglevPhase) -> bool {
        if V8_FLAGS.turbolev_phase_filter.value().is_null() {
            return true;
        }
        if strcmp(V8_FLAGS.turbolev_phase_filter.value().raw(), c"*".as_ptr()) == 0 {
            return true;
        }
        rt::object!(
            string,
            phase_name = normalize_phase_name(Ptr::to(
                &mut rt::scoped(string::with_value(maglev_phase::phase_name(phase), rt::zeroed!(allocator<i8>))).0
            ))
        );
        rt::object!(
            ss = stringstream::construct_with_string(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        V8_FLAGS.turbolev_phase_filter.value(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                ios_base::OUT | ios_base::IN
            )
        );
        rt::scoped!(string, token = string::new());
        while rt::virtual_base::<istream, ios>(getline_with_dlm(ss.cast(), token.p(), b',' as i8), -3).to_bool() {
            if {
                rt::scoped!(string, t = string::new_copy(token.p()));
                rt::object!(string, t_2 = normalize_phase_name(t.p()));
                phase_name.find(t_2, 0) != usize::MAX
            } {
                return true;
            }
        }
        false
    }

    pub unsafe fn construct(&self, data: Ptr<PipelineData>, linkage: Ptr<Linkage>) {
        self.m().data = data;
        self.m().compilation_info = {
            MaglevCompilationInfo::new_for_turbolev(
                data.isolate(),
                data.broker(),
                data.info().closure(),
                data.info().shared_info(),
                data.info().bytecode_array(),
                data.info().osr_offset(),
                data.info().function_context_specializing(),
                Ptr::to(&mut rt::scoped(string::new_copy(data.info().debug_name())).0),
            )
        };
        // We need to be certain that the parameter count reported by our output
        // Code object matches what the code we compile expects. Otherwise, this
        // may lead to effectively signature mismatches during function calls. This
        // CHECK is a defense-in-depth measure to ensure this doesn't happen.
        let _cmp = self.compilation_info.toplevel_compilation_unit().parameter_count() as usize
            == linkage.get_incoming_descriptor().parameter_slot_count();
        rt::check!(_cmp, v8_fatal, c"compilation_info_->toplevel_compilation_unit()->parameter_count() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
        // We always create a MaglevGraphLabeller in order to record source positions.
        // TODO(victorgomes): Investigate support for Turbolev without
        // MaglevGraphLabeller
        self.compilation_info.set_graph_labeller(rt::new_at(
            rt::operator_new(size_of::<MaglevGraphLabeller>()).cast::<MaglevGraphLabeller>(),
            MaglevGraphLabeller::new(),
        ));
        self.compilation_info.set_optimization_id(data.info().optimization_id());
    }

    pub unsafe fn print_maglev_graph(&self, phase: MaglevPhase) {
        let code_tracer = self.data.get_code_tracer();
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_str(print_str(print_str(tracing_scope.stream(), c"\n----- ".p()), phase_name(phase)), c" -----".p())
            .shl(Some(endl_plain));
        print_graph(tracing_scope.stream(), self.graph, phase);
    }
}

macro_rules! c_reset {
    () => {
        if crate::src::flags::flags::V8_FLAGS.log_colour.to_value() {
            c"\x1b[0m".p()
        } else {
            Ptr::new(rt::EMPTY.as_ptr())
        }
    };
}
pub(crate) use c_reset;

macro_rules! c_gray {
    () => {
        if crate::src::flags::flags::V8_FLAGS.log_colour.to_value() {
            c"\x1b[90m".p()
        } else {
            Ptr::new(rt::EMPTY.as_ptr())
        }
    };
}
pub(crate) use c_gray;

pub unsafe fn print_inlining_tree_js_heap_broker(
    os: Ptr<ostream>,
    broker: Ptr<JSHeapBroker>,
    node: Ptr<InliningTreeDebugInfo>,
    prefix: Ptr<string>,
    is_last: bool,
) {
    rt::dcheck!(!node.details.is_null());
    let details = node.details;
    rt::dcheck!(!details.is_eager_inline || details.is_small_function);
    let max_budget = (if details.is_small_function {
        V8_FLAGS.p().max_inlined_bytecode_size_small_total.p()
    } else {
        V8_FLAGS.p().max_inlined_bytecode_size_cumulative.p()
    })
    .to_value();
    let freq = details.call_frequency as f64;
    let length = node.shared.get_bytecode_array(broker).length();
    rt::scoped!(string, loop_details = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
    if details.peeled_iteration_count > 0 {
        if V8_FLAGS.maglev_optimistic_peeled_loops.to_value() && node.details.peeled_iteration_count == 1 {
            loop_details.assign_str_2(c" (speel)".p());
        } else {
            loop_details.assign_str_2(c" (peel)".p());
        }
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        print_str(
            print_string(
                print_string(
                    print_str(
                        print_brief(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_str(
                                                                print_str(
                                                                    print_str(
                                                                        print_string(print_str(os, c_gray!()), prefix),
                                                                        (if is_last {
                                                                            c"└".p().cast::<[i8; 4]>()
                                                                        } else {
                                                                            c"├".p().cast::<[i8; 4]>()
                                                                        })
                                                                        .cast(),
                                                                    ),
                                                                    (if node.children.empty() {
                                                                        c"──".p().cast::<[i8; 7]>()
                                                                    } else {
                                                                        c"┬─".p().cast::<[i8; 7]>()
                                                                    })
                                                                    .cast(),
                                                                ),
                                                                c_reset!(),
                                                            ),
                                                            c" ".p(),
                                                        )
                                                        .shl_i32(node.order),
                                                        c_gray!(),
                                                    ),
                                                    c" (".p(),
                                                )
                                                .shl_i32(node.budget),
                                                c"/".p(),
                                            )
                                            .shl_i32(max_budget),
                                            c")".p(),
                                        ),
                                        c_reset!(),
                                    ),
                                    c" ".p(),
                                ),
                                if details.is_eager_inline { c"⚡ ".p() } else { c"   ".p() },
                            ),
                            Ptr::to(&mut Brief::new(node.shared.object().deref().base.base)),
                        ),
                        if V8_FLAGS.log_colour.to_value() { c"\x1b[91m".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                    ),
                    {
                        if details.loop_depth > 0 {
                            to_string(t.p().raw(), details.loop_depth);
                            add_str(t_2.p(), c" ↺".p(), t.live());
                        } else {
                            *t_2.p().m() = string::with_value(c"  ".p(), rt::zeroed!(allocator<i8>));
                        }
                        t_2.live()
                    },
                ),
                loop_details.p(),
            ),
            c_reset!(),
        );
    }
    print_str(print_str(os, c_gray!()), c" (f:".p());
    if freq >= 1000.0 {
        print_str(print___iom_t5(os.shl_2(Some(fixed_plain)), setprecision_2(1)).shl_f64(freq / 1000.0), c"k".p());
    } else {
        os.shl_2(Some(defaultfloat_plain)).shl_f64(freq);
    }
    print_str(print_str(print_str(os, c", l:".p()).shl_i32(length), c")\n".p()), c_reset!());
    rt::object!(string, mut new_prefix = add_string_copy(prefix, if is_last { c" ".p() } else { c"│".p() }));
    let mut i: usize = 0;
    while i < node.children.size() {
        print_inlining_tree_js_heap_broker(
            os,
            broker,
            *node.children.index_mut(i),
            new_prefix.p(),
            i == node.children.size().wrapping_sub(1),
        );
        i += 1;
    }
}

pub unsafe fn print_inlining_tree(os: Ptr<ostream>, graph: Ptr<Graph>) {
    let root = graph.inlining_tree_debug_info();
    if root.is_null() {
        return;
    }
    print_brief(
        print_str(os, c"🧩 Functions inlined into ".p()),
        Ptr::to(&mut Brief::new(root.shared.object().deref().base.base)),
    );
    if graph.is_osr() {
        print_str(
            print_str(
                print_str(
                    os,
                    if V8_FLAGS.log_colour.to_value() { c"\x1b[91m".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                ),
                c" (OSR)".p(),
            ),
            c_reset!(),
        );
    }
    print_str(os, c"\n".p());
    rt::dcheck!(root.details.is_null());
    let mut i: usize = 0;
    while i < root.children.size() {
        print_inlining_tree_js_heap_broker(
            os,
            graph.broker(),
            *root.children.index_mut(i),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
            i == root.children.size().wrapping_sub(1),
        );
        i += 1;
    }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn print_inlining_tree_debug_info(&self) {
        if !self.data.info().shared_info().passes_filter(V8_FLAGS.trace_turbo_filter.to_value()) {
            return;
        }
        let code_tracer = self.data.get_code_tracer();
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_inlining_tree(tracing_scope.stream(), self.graph);
    }

    pub unsafe fn print_bytecode(&self) {
        // DCHECK(data.info()->trace_turbo_graph() || v8_flags.print_turbolev_frontend);
        let top_level_unit = self.compilation_info.toplevel_compilation_unit();
        let code_tracer = self.data.get_code_tracer();
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_str(tracing_scope.stream(), c"\n----- Bytecode before MaglevGraphBuilding -----\n".p())
            .shl(Some(endl_plain));
        print_brief(
            print_str(tracing_scope.stream(), c"Function: ".p()),
            Ptr::to(&mut Brief::new(self.compilation_info.toplevel_function().deref().base.base)),
        )
        .shl(Some(endl_plain));
        BytecodeArray::disassemble_bytecode_array(top_level_unit.bytecode().object(), tracing_scope.stream());
        print_with_os(top_level_unit.feedback().object().deref().base.base, tracing_scope.stream());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderPhase {
    pub _empty: u8,
}

impl MaglevGraphBuilderPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::MaglevGraphBuilding;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevMaglevGraphBuilding".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevMaglevGraphBuilding") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        // TODO(victorgomes): These could be initialized inside the graph builder
        // constructor.
        let broker = graph.broker();
        let local_isolate = broker.local_isolate_or_isolate();
        let compilation_info = graph.compilation_info();
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                local_isolate,
                compilation_info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        phase_result_from_bool(graph_builder.build())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinerPhase {
    pub _empty: u8,
}

impl InlinerPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::Inlining;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevInlining".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevInlining") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        let inliner = MaglevInliner::new(graph);
        phase_result_from_bool(inliner.run())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelerPhase {
    pub _empty: u8,
}

impl LoopPeelerPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::LoopPeeling;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevLoopPeeling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevLoopPeeling") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>, peeled: Ptr<bool>) -> PhaseResult {
        rt::object!(peeler = MaglevLoopPeeler::construct(graph));
        *peeled.m() = peeler.run();
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncationPhase {
    pub _empty: u8,
}

impl TruncationPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::Truncation;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevTruncation".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevTruncation") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        rt::object!(propagate = GraphBackwardProcessor::<PropagateTruncationProcessor>::construct(graph));
        propagate.process_graph(graph);
        // TODO(victorgomes): Support identities to flow to next passes?
        rt::object!(truncate = GraphProcessor::<TruncationProcessor>::construct(graph));
        truncate.process_graph(graph);
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiUntaggingPhase {
    pub _empty: u8,
}

impl PhiUntaggingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::PhiUntagging;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevPhiUntagging".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevPhiUntagging") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(representation_selector = MaglevPhiRepresentationSelector::construct(graph));
        let processor = GraphProcessor::<
            NodeMultiProcessor<Ptr<ReachableExceptionHandlerTracker>, Ptr<MaglevPhiRepresentationSelector>>,
        >::new_maglev_phi_representation_selector(tracker, representation_selector);
        processor.process_graph(graph);
        if graph.may_have_unreachable_blocks() {
            graph.remove_unreachable_blocks();
        }
        {
            rt::object!(t = SmiSizeCheckEliminator::construct(graph));
            t.run();
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::EscapeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevEscapeAnalysis".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevEscapeAnalysis") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        let compilation_info = graph.compilation_info();
        // TODO(dmercadier): use a proper temporary zone.
        let temp_zone = graph.zone();
        EscapeAnalysis::run(graph, compilation_info, temp_zone);
        // Comparing an elided object with another one folds a branch.
        if graph.may_have_unreachable_blocks() {
            graph.remove_unreachable_blocks();
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchThreadingPhase {
    pub _empty: u8,
}

impl BranchThreadingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::BranchThreading;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevBranchThreading".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevBranchThreading") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        {
            rt::object!(t = BranchThreader::construct(graph));
            t.run();
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeAnalysisPhase {
    pub _empty: u8,
}

impl RangeAnalysisPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::RangeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevRangeAnalysis".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevRangeAnalysis") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>, ranges: Ptr<NodeRanges>) -> PhaseResult {
        ranges.process_graph();
        if V8_FLAGS.trace_maglev_range_analysis.to_value() {
            ranges.print();
        }
        if V8_FLAGS.maglev_range_verification.to_value() {
            rt::object!(verifier = GraphProcessor::<MaglevRangeVerificationProcessor>::construct(graph, ranges));
            verifier.process_graph(graph);
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostOptimizerPhase {
    pub _empty: u8,
}

impl PostOptimizerPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::PostOptimizer;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevPostOptimizer".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevPostOptimizer") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>, ranges: Ptr<NodeRanges>) -> PhaseResult {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, exception_handler_tracker));
        rt::object!(optimizer = MaglevGraphOptimizer::construct(graph, kna_processor, ranges));
        let mut cse = CommonSubexpressionEliminationProcessor::new(kna_processor);
        let optimization_pass = GraphProcessorMaglevGraphOptimizer::new_recompute_known_node_aspects_processor(
            optimizer,
            cse.p(),
            exception_handler_tracker,
            kna_processor,
        );
        optimization_pass.process_graph(graph);
        // Remove unreachable blocks if we have any.
        if graph.may_have_unreachable_blocks() {
            graph.remove_unreachable_blocks();
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePhiUntaggingPhase {
    pub _empty: u8,
}

impl PrePhiUntaggingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::PrePhiUntagging;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevPrePhiUntagging".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevPrePhiUntagging") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, exception_handler_tracker));
        rt::object!(optimizer = MaglevGraphOptimizer::construct(graph, kna_processor, /* ranges= */ Ptr::null()));
        rt::local!(optimization_pass, GraphProcessor<NodeMultiProcessorMaglevGraphOptimizer>);
        {
            rt::object!(t = RecomputePhiUseHintsProcessor::construct(graph.zone()));
            rt::object!(t_2 = BoundsCheckEliminationProcessor::construct(graph));
            optimization_pass.construct(optimizer, exception_handler_tracker, kna_processor, t, t_2);
        }
        let _optimization_pass = rt::guard(optimization_pass);
        optimization_pass.process_graph(graph);
        // Remove unreachable blocks if we have any.
        if graph.may_have_unreachable_blocks() {
            graph.remove_unreachable_blocks();
        }
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostHocPhase {
    pub _empty: u8,
}

impl PostHocPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::AnyUseMarking;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevAnyUseMarking".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevAnyUseMarking") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        graph.unwrap_deopt_frames();
        graph.unwrap_virtual_objects();
        // Escape analysis.
        rt::local!(
            processor,
            GraphProcessor<NodeMultiProcessor<ReturnedValueRepresentationSelector, AnyUseMarkingProcessor>>
        );
        {
            rt::object!(t = AnyUseMarkingProcessor::construct(!V8_FLAGS.turbolev_escape_analysis.to_value()));
            processor.construct(t);
        }
        let _processor = rt::guard(processor);
        processor.process_graph(graph);
        PhaseResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingPhase {
    pub _empty: u8,
}

impl DeadNodeSweepingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::DeadNodeSweeping;

    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurbolevDeadNodeSweeping".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurbolevDeadNodeSweeping") }

    #[inline]
    pub unsafe fn run(&self, graph: Ptr<Graph>) -> PhaseResult {
        // Dead nodes elimination (which, amongst other things, cleans up the left
        // overs of escape analysis).
        let processor = GraphProcessor::<DeadNodeSweepingProcessor>::new_2();
        processor.process_graph(graph);
        PhaseResult::Continue
    }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn run_as_branch_threading_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), BranchThreadingPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), BranchThreadingPhase::phase_name())
        );
        let phase = rt::room!(BranchThreadingPhase);
        synchronization_point!(BranchThreadingPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(BranchThreadingPhase::PHASE)) {
                self.print_maglev_graph(BranchThreadingPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, BranchThreadingPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_dead_node_sweeping_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), DeadNodeSweepingPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), DeadNodeSweepingPhase::phase_name())
        );
        let phase = rt::room!(DeadNodeSweepingPhase);
        synchronization_point!(DeadNodeSweepingPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(DeadNodeSweepingPhase::PHASE)) {
                self.print_maglev_graph(DeadNodeSweepingPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, DeadNodeSweepingPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_escape_analysis_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), EscapeAnalysisPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), EscapeAnalysisPhase::phase_name())
        );
        let phase = rt::room!(EscapeAnalysisPhase);
        synchronization_point!(EscapeAnalysisPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(EscapeAnalysisPhase::PHASE)) {
                self.print_maglev_graph(EscapeAnalysisPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, EscapeAnalysisPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_inliner_phase(&self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), InlinerPhase::phase_name()));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(self.data.node_origins(), InlinerPhase::phase_name())
        );
        let phase = rt::room!(InlinerPhase);
        synchronization_point!(InlinerPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(InlinerPhase::PHASE)) {
                self.print_maglev_graph(InlinerPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, InlinerPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_loop_peeler_phase(&self, args: Ptr<Ptr<bool>>) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), LoopPeelerPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), LoopPeelerPhase::phase_name())
        );
        let phase = rt::room!(LoopPeelerPhase);
        synchronization_point!(LoopPeelerPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph, *args);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(LoopPeelerPhase::PHASE)) {
                self.print_maglev_graph(LoopPeelerPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, LoopPeelerPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_maglev_graph_builder_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), MaglevGraphBuilderPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), MaglevGraphBuilderPhase::phase_name())
        );
        let phase = rt::room!(MaglevGraphBuilderPhase);
        synchronization_point!(MaglevGraphBuilderPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(MaglevGraphBuilderPhase::PHASE)) {
                self.print_maglev_graph(MaglevGraphBuilderPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, MaglevGraphBuilderPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_phi_untagging_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PhiUntaggingPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), PhiUntaggingPhase::phase_name())
        );
        let phase = rt::room!(PhiUntaggingPhase);
        synchronization_point!(PhiUntaggingPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(PhiUntaggingPhase::PHASE)) {
                self.print_maglev_graph(PhiUntaggingPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, PhiUntaggingPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_post_hoc_phase(&self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PostHocPhase::phase_name()));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(self.data.node_origins(), PostHocPhase::phase_name())
        );
        let phase = rt::room!(PostHocPhase);
        synchronization_point!(PostHocPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(PostHocPhase::PHASE)) {
                self.print_maglev_graph(PostHocPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, PostHocPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_post_optimizer_phase_ptrrtcvoid(&self, args: Ptr<Ptr<rt::c_void>>) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PostOptimizerPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), PostOptimizerPhase::phase_name())
        );
        let phase = rt::room!(PostOptimizerPhase);
        synchronization_point!(PostOptimizerPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph, Ptr::null());
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(PostOptimizerPhase::PHASE)) {
                self.print_maglev_graph(PostOptimizerPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, PostOptimizerPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_post_optimizer_phase_node_ranges(&self, args: Ptr<Ptr<NodeRanges>>) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PostOptimizerPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), PostOptimizerPhase::phase_name())
        );
        let phase = rt::room!(PostOptimizerPhase);
        synchronization_point!(PostOptimizerPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph, *args);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(PostOptimizerPhase::PHASE)) {
                self.print_maglev_graph(PostOptimizerPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, PostOptimizerPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_pre_phi_untagging_phase(&self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), PrePhiUntaggingPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), PrePhiUntaggingPhase::phase_name())
        );
        let phase = rt::room!(PrePhiUntaggingPhase);
        synchronization_point!(PrePhiUntaggingPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(PrePhiUntaggingPhase::PHASE)) {
                self.print_maglev_graph(PrePhiUntaggingPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, PrePhiUntaggingPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_range_analysis_phase(&self, args: Ptr<NodeRanges>) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), RangeAnalysisPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), RangeAnalysisPhase::phase_name())
        );
        let phase = rt::room!(RangeAnalysisPhase);
        synchronization_point!(RangeAnalysisPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph, args);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(RangeAnalysisPhase::PHASE)) {
                self.print_maglev_graph(RangeAnalysisPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, RangeAnalysisPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_as_truncation_phase(&self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(self.data.pipeline_statistics(), TruncationPhase::phase_name()));
        rt::object!(
            origin_scope =
                NodeOriginTablePhaseScope::construct(self.data.node_origins(), TruncationPhase::phase_name())
        );
        let phase = rt::room!(TruncationPhase);
        synchronization_point!(TruncationPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        self.graph.broker().local_isolate_or_isolate().heap_mut().safepoint();
        let result = phase.run(self.graph);
        if matches!(result, PhaseResult::Continue) {
            if self.should_print_maglev_graph(optional_2::from_value_2(TruncationPhase::PHASE)) {
                self.print_maglev_graph(TruncationPhase::PHASE);
            }
            if self.compilation_info.trace_json_enabled() {
                print_maglev_graph_as_json(self.compilation_info.get(), self.graph, TruncationPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run(&self) -> optional_2<Ptr<Graph>> {
        if self.should_print_maglev_graph(optional_2::from_nullopt_t(NULLOPT)) {
            self.print_bytecode();
        }
        self.m().graph = Graph::make(self.compilation_info.get());
        if matches!(self.run_as_maglev_graph_builder_phase(), PhaseResult::Abort) {
            return optional_2::new();
        }
        if V8_FLAGS.turbolev_non_eager_inlining.to_value() {
            if matches!(self.run_as_inliner_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if V8_FLAGS.turbolev_non_eager_loop_peeling.to_value() {
            let mut peeled = false;
            if matches!(self.run_as_loop_peeler_phase(Ptr::to(&mut peeled.p())), PhaseResult::Abort) {
                return optional_2::new();
            }
            // Escape analysis below finds more in an optimized graph.
            if peeled || V8_FLAGS.turbolev_escape_analysis.to_value() {
                if matches!(self.run_as_post_optimizer_phase_ptrrtcvoid(Ptr::to(&mut Ptr::null())), PhaseResult::Abort)
                {
                    return optional_2::new();
                }
            }
        }
        if V8_FLAGS.turbolev_escape_analysis.to_value() {
            // This runs before Phi untagging, so that Phi untagging can untag the Phis
            // created by Escape Analysis. PrePhiUntaggingPhase optimizes the result.
            if matches!(self.run_as_escape_analysis_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if V8_FLAGS.turbolev_branch_threading.to_value() {
            // Behind escape analysis, which removes the allocations of iterator
            // results, and before representations get chosen.
            if matches!(self.run_as_branch_threading_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if V8_FLAGS.maglev_truncation.to_value() && self.graph.may_have_truncation() {
            if matches!(self.run_as_truncation_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if V8_FLAGS.turbolev_untagged_phis.to_value() {
            if matches!(self.run_as_pre_phi_untagging_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
            if matches!(self.run_as_phi_untagging_phase(), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if V8_FLAGS.maglev_range_analysis.to_value() {
            rt::object!(ranges = NodeRanges::construct(self.graph));
            if matches!(self.run_as_range_analysis_phase(ranges), PhaseResult::Abort) {
                return optional_2::new();
            }
            if matches!(self.run_as_post_optimizer_phase_node_ranges(Ptr::to(&mut { ranges })), PhaseResult::Abort) {
                return optional_2::new();
            }
        }
        if matches!(self.run_as_post_hoc_phase(), PhaseResult::Abort) {
            return optional_2::new();
        }
        if matches!(self.run_as_dead_node_sweeping_phase(), PhaseResult::Abort) {
            return optional_2::new();
        }
        if V8_FLAGS.print_turbolev_inline_functions.to_value() {
            self.print_inlining_tree_debug_info();
        }
        optional_2::from_value_2(self.graph)
    }
}
