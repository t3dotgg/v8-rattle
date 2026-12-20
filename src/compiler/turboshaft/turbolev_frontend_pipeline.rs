// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-frontend-pipeline.cc, src/compiler/turboshaft/turbolev-frontend-pipeline.h

use crate::copies::lib::istream::{basic_istream, getline_with_dlm};
use crate::experimental::redline::commands::minimize_command;
use crate::imports::strcmp;
use crate::lib::algorithm::{remove_if, transform_i8};
use crate::lib::ctype::tolower;
use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::{basic_ios, defaultfloat, fixed, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrMaglevCompilationInfo, allocator};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, add_str_move, add_str_string, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::v8_fatal;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackVectorRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTablePhaseScope;
use crate::src::compiler::pipeline_statistics::PhaseScope;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::base::logging::cmp_eq_impl_usize;
use crate::src::copies::lib::ostream::endl;
use crate::src::diagnostics::code_tracer::StreamScope;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_phase;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, InliningTreeDebugInfo};
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::print_graph;
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor, GraphProcessor, GraphProcessorReachableExceptionHandlerTracker,
    GraphProcessorReturnedValueRepresentationSelector,
    NodeMultiProcessorMaglevGraphOptimizerRecomputeKnownNodeAspectsProcessor,
    NodeMultiProcessorMaglevGraphOptimizerRecomputePhiUseHintsProcessor,
};
use crate::src::maglev::maglev_graph_serializer::print_maglev_graph_as_json;
use crate::src::maglev::maglev_inlining::MaglevInliner;
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler;
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    AnyUseMarkingProcessor, BoundsCheckEliminationProcessor, CommonSubexpressionEliminationProcessor,
    DeadNodeSweepingProcessor, ReachableExceptionHandlerTracker, RecomputePhiUseHintsProcessor,
};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
use crate::src::maglev::maglev_truncation::{PropagateTruncationProcessor, TruncationProcessor};
use crate::src::maglev::turbolev_escape_analysis::EscapeAnalysis;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged_impl::print_with_os;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevFrontendPipeline {
    pub data: *mut PipelineData,
    pub compilation_info: UniquePtrMaglevCompilationInfo,
    pub graph: *mut Graph,
}

impl TurbolevFrontendPipeline {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMaglevCompilationInfo::destroy_2::<()>(&raw mut (*this).compilation_info);
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info.arrow())
    }

    #[inline]
    pub unsafe fn should_print_maglev_graph(this: *mut Self, mut phase: optional<MaglevPhase>) -> bool {
        if !OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info((*this).data))
            && !(*V8_FLAGS.p()).print_turbolev_frontend.to_bool()
        {
            return false;
        }
        if phase.base.base.base.base.base.has_value()
            && !Self::turbolev_phase_matches_filter(this, *optional::<MaglevPhase>::value_mut(&raw mut phase))
        {
            return false;
        }
        true
    }
}

impl rt::Destroy for TurbolevFrontendPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurbolevFrontendPipeline) { TurbolevFrontendPipeline::destroy(this) }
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

pub unsafe fn normalize_phase_name(ret: *mut basic_string<i8>, str_: *mut basic_string<i8>) {
    <basic_string<i8>>::erase_with_last(
        str_,
        __wrap_iter::<*const i8>::from_ptr(remove_if::<i8, NormalizePhaseNameClosure>(
            <basic_string<i8>>::begin(str_),
            <basic_string<i8>>::end(str_),
            NormalizePhaseNameClosure { _empty: 0 },
        )),
        __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end(str_)),
    );
    transform_i8::<NormalizePhaseNameClosure_2>(
        <basic_string<i8>>::begin(str_),
        <basic_string<i8>>::end(str_),
        <basic_string<i8>>::begin(str_),
        NormalizePhaseNameClosure_2 { _empty: 0 },
    );
    <basic_string<i8>>::construct_move(ret, str_);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizePhaseNameClosure {
    pub _empty: u8,
}

impl NormalizePhaseNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'-' || c as u8 == b' ' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizePhaseNameClosure_2 {
    pub _empty: u8,
}

impl NormalizePhaseNameClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { tolower(c as i32) }
}

impl minimize_command::Call<i8, bool, 0, (), 0> for NormalizePhaseNameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: i8) -> bool { NormalizePhaseNameClosure::call(this, c) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, c: u8) -> i32;
}

impl Call for NormalizePhaseNameClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> i32 { NormalizePhaseNameClosure_2::call(this, c) }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn turbolev_phase_matches_filter(this: *mut Self, phase: MaglevPhase) -> bool {
        if (*V8_FLAGS.p()).turbolev_phase_filter.value().is_null() {
            return true;
        }
        if strcmp((*V8_FLAGS.p()).turbolev_phase_filter.value(), c"*".as_ptr()) == 0 {
            return true;
        }
        rt::local!(phase_name, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), maglev_phase::phase_name(phase), rt::zeroed!(allocator<i8>));
            normalize_phase_name(phase_name, t.live());
        }
        let _phase_name = rt::guard(phase_name);
        rt::local!(ss, basic_stringstream);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                (*V8_FLAGS.p()).turbolev_phase_filter.value(),
                rt::zeroed!(allocator<i8>),
            );
            basic_stringstream::construct_with_s_move(ss, t.live(), ios_base::OUT | ios_base::IN);
        }
        let _ss = rt::guard(ss);
        rt::object!(basic_string<i8>, token = <basic_string<i8>>::construct());
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            getline_with_dlm(ss as *mut basic_istream, token, b',' as i8),
            -3,
        )) {
            if {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                normalize_phase_name(t_2.p(), {
                    <basic_string<i8>>::construct_copy(t.p(), token);
                    t.live()
                });
                <basic_string<i8>>::find(phase_name, t_2.live(), 0) != usize::MAX
            } {
                return true;
            }
        }
        false
    }

    pub unsafe fn construct(this: *mut Self, data: *mut PipelineData, linkage: *mut Linkage) {
        (*this).data = data;
        (*this).compilation_info = {
            rt::temp!(t, basic_string<i8>);
            MaglevCompilationInfo::new_for_turbolev(
                PipelineData::isolate(data),
                PipelineData::broker(data),
                OptimizedCompilationInfo::closure(PipelineData::info(data)),
                OptimizedCompilationInfo::shared_info(PipelineData::info(data)),
                OptimizedCompilationInfo::bytecode_array(PipelineData::info(data)),
                OptimizedCompilationInfo::osr_offset(PipelineData::info(data)),
                OptimizedCompilationInfo::function_context_specializing(PipelineData::info(data)),
                {
                    <basic_string<i8>>::construct_copy(
                        t.p(),
                        OptimizedCompilationInfo::debug_name(PipelineData::info(data)),
                    );
                    t.live()
                },
            )
        };
        // We need to be certain that the parameter count reported by our output
        // Code object matches what the code we compile expects. Otherwise, this
        // may lead to effectively signature mismatches during function calls. This
        // CHECK is a defense-in-depth measure to ensure this doesn't happen.
        let _cmp = cmp_eq_impl_usize(
            MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
                (*this).compilation_info.arrow(),
            )),
            CallDescriptor::parameter_slot_count(Linkage::get_incoming_descriptor(linkage)),
        );
        rt::check!(_cmp, v8_fatal, c"compilation_info_->toplevel_compilation_unit()->parameter_count() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
        // We always create a MaglevGraphLabeller in order to record source positions.
        // TODO(victorgomes): Investigate support for Turbolev without
        // MaglevGraphLabeller
        MaglevCompilationInfo::set_graph_labeller(
            (*this).compilation_info.arrow(),
            rt::new_at(
                rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                MaglevGraphLabeller::new(),
            ),
        );
        MaglevCompilationInfo::set_optimization_id(
            (*this).compilation_info.arrow(),
            OptimizedCompilationInfo::optimization_id(PipelineData::info(data)),
        );
    }

    pub unsafe fn print_maglev_graph(this: *mut Self, phase: MaglevPhase) {
        let code_tracer = PipelineData::get_code_tracer((*this).data);
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        basic_ostream::shl(
            print_str(
                print_str(print_str(StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()), phase_name(phase)),
                c" -----".as_ptr(),
            ),
            Some(endl),
        );
        print_graph(StreamScope::stream(tracing_scope), (*this).graph, phase);
    }
}

macro_rules! c_reset {
    () => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).log_colour.to_bool() {
            c"\x1b[0m".as_ptr()
        } else {
            rt::EMPTY.as_ptr()
        }
    };
}
pub(crate) use c_reset;

macro_rules! c_gray {
    () => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).log_colour.to_bool() {
            c"\x1b[90m".as_ptr()
        } else {
            rt::EMPTY.as_ptr()
        }
    };
}
pub(crate) use c_gray;

pub unsafe fn print_inlining_tree_js_heap_broker(
    os: *mut basic_ostream,
    broker: *mut JSHeapBroker,
    node: *mut InliningTreeDebugInfo,
    prefix: *const basic_string<i8>,
    is_last: bool,
) {
    let details = (*node).details;
    let max_budget = (*if (*details).is_small_function {
        &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_small_total
    } else {
        &raw mut (*V8_FLAGS.p()).max_inlined_bytecode_size_cumulative
    })
    .to_i32();
    let freq = (*details).call_frequency as f64;
    let length =
        BytecodeArrayRef::length(&SharedFunctionInfoRef::get_bytecode_array(&raw const (*node).shared, broker));
    rt::object!(
        basic_string<i8>,
        loop_details = <basic_string<i8>>::construct_with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
    );
    if (*details).peeled_iteration_count > 0 {
        if (*V8_FLAGS.p()).maglev_optimistic_peeled_loops.to_bool() && (*(*node).details).peeled_iteration_count == 1 {
            <basic_string<i8>>::assign_str_2(loop_details, c" (speel)".as_ptr());
        } else {
            <basic_string<i8>>::assign_str_2(loop_details, c" (peel)".as_ptr());
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_str(
            print_string(
                print_string(
                    print_str(
                        print_brief(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            basic_ostream::shl_i32(
                                                print_str(
                                                    basic_ostream::shl_i32(
                                                        print_str(
                                                            print_str(
                                                                basic_ostream::shl_i32(
                                                                    print_str(
                                                                        print_str(
                                                                            print_str(
                                                                                print_str(
                                                                                    print_string(
                                                                                        print_str(os, c_gray!()),
                                                                                        prefix,
                                                                                    ),
                                                                                    if is_last {
                                                                                        c"└".as_ptr() as *const [i8; 4]
                                                                                    } else {
                                                                                        c"├".as_ptr() as *const [i8; 4]
                                                                                    }
                                                                                        as *const i8,
                                                                                ),
                                                                                if ZoneVector::<
                                                                                    *mut InliningTreeDebugInfo,
                                                                                >::empty(
                                                                                    &raw const (*node).children
                                                                                ) {
                                                                                    c"──".as_ptr() as *const [i8; 7]
                                                                                } else {
                                                                                    c"┬─".as_ptr() as *const [i8; 7]
                                                                                }
                                                                                    as *const i8,
                                                                            ),
                                                                            c_reset!(),
                                                                        ),
                                                                        c" ".as_ptr(),
                                                                    ),
                                                                    (*node).order,
                                                                ),
                                                                c_gray!(),
                                                            ),
                                                            c" (".as_ptr(),
                                                        ),
                                                        (*node).budget,
                                                    ),
                                                    c"/".as_ptr(),
                                                ),
                                                max_budget,
                                            ),
                                            c")".as_ptr(),
                                        ),
                                        c_reset!(),
                                    ),
                                    c" ".as_ptr(),
                                ),
                                if (*details).is_eager_inline { c"⚡ ".as_ptr() } else { c"   ".as_ptr() },
                            ),
                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                SharedFunctionInfoRef::object(&raw const (*node).shared).deref().base.base,
                            ),
                        ),
                        if (*V8_FLAGS.p()).log_colour.to_bool() { c"\x1b[91m".as_ptr() } else { rt::EMPTY.as_ptr() },
                    ),
                    {
                        if (*details).loop_depth > 0 {
                            add_str_move(t_2.p(), c" ↺".as_ptr(), {
                                to_string(t.p(), (*details).loop_depth);
                                t.live()
                            });
                        } else {
                            <basic_string<i8>>::construct_with_s(t_2.p(), c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_2.live()
                    },
                ),
                loop_details,
            ),
            c_reset!(),
        );
    }
    print_str(print_str(os, c_gray!()), c" (f:".as_ptr());
    if freq >= 1000.0 {
        print_str(
            basic_ostream::shl_f64(
                print___iom_t5(basic_ostream::shl_2(os, Some(fixed)), setprecision_2(1)),
                freq / 1000.0,
            ),
            c"k".as_ptr(),
        );
    } else {
        basic_ostream::shl_f64(basic_ostream::shl_2(os, Some(defaultfloat)), freq);
    }
    print_str(print_str(basic_ostream::shl_i32(print_str(os, c", l:".as_ptr()), length), c")\n".as_ptr()), c_reset!());
    let mut new_prefix = rt::room!(basic_string<i8>);
    add_str_string(&raw mut new_prefix, prefix, if is_last { c" ".as_ptr() } else { c"│".as_ptr() });
    let _new_prefix = rt::guard(&raw mut new_prefix);
    let mut i: usize = 0;
    while i < ZoneVector::<*mut InliningTreeDebugInfo>::size(&raw const (*node).children) {
        print_inlining_tree_js_heap_broker(
            os,
            broker,
            *ZoneVector::<*mut InliningTreeDebugInfo>::index(&raw mut (*node).children, i),
            &raw const new_prefix,
            i == ZoneVector::<*mut InliningTreeDebugInfo>::size(&raw const (*node).children).wrapping_sub(1),
        );
        i += 1;
    }
}

pub unsafe fn print_inlining_tree(os: *mut basic_ostream, graph: *mut Graph) {
    let root = Graph::inlining_tree_debug_info(graph);
    if root.is_null() {
        return;
    }
    print_brief(
        print_str(os, c"🧩 Functions inlined into ".as_ptr()),
        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
            SharedFunctionInfoRef::object(&raw const (*root).shared).deref().base.base,
        ),
    );
    if Graph::is_osr(graph) {
        print_str(
            print_str(
                print_str(
                    os,
                    if (*V8_FLAGS.p()).log_colour.to_bool() { c"\x1b[91m".as_ptr() } else { rt::EMPTY.as_ptr() },
                ),
                c" (OSR)".as_ptr(),
            ),
            c_reset!(),
        );
    }
    print_str(os, c"\n".as_ptr());
    let mut i: usize = 0;
    while i < ZoneVector::<*mut InliningTreeDebugInfo>::size(&raw const (*root).children) {
        {
            rt::temp!(t, basic_string<i8>);
            print_inlining_tree_js_heap_broker(
                os,
                Graph::broker(graph),
                *ZoneVector::<*mut InliningTreeDebugInfo>::index(&raw mut (*root).children, i),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                i == ZoneVector::<*mut InliningTreeDebugInfo>::size(&raw const (*root).children).wrapping_sub(1),
            );
        }
        i += 1;
    }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn print_inlining_tree_debug_info(this: *mut Self) {
        if !SharedFunctionInfo::passes_filter(
            OptimizedCompilationInfo::shared_info(PipelineData::info((*this).data)).arrow().arrow(),
            (*V8_FLAGS.p()).trace_turbo_filter.to_str(),
        ) {
            return;
        }
        let code_tracer = PipelineData::get_code_tracer((*this).data);
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_inlining_tree(StreamScope::stream(tracing_scope), (*this).graph);
    }

    pub unsafe fn print_bytecode(this: *mut Self) {
        let top_level_unit = MaglevCompilationInfo::toplevel_compilation_unit((*this).compilation_info.arrow());
        let code_tracer = PipelineData::get_code_tracer((*this).data);
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        basic_ostream::shl(
            print_str(
                StreamScope::stream(tracing_scope),
                c"\n----- Bytecode before MaglevGraphBuilding -----\n".as_ptr(),
            ),
            Some(endl),
        );
        basic_ostream::shl(
            print_brief(
                print_str(StreamScope::stream(tracing_scope), c"Function: ".as_ptr()),
                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                    MaglevCompilationInfo::toplevel_function((*this).compilation_info.arrow()).deref().base.base,
                ),
            ),
            Some(endl),
        );
        BytecodeArray::disassemble_bytecode_array(
            BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(top_level_unit)),
            StreamScope::stream(tracing_scope),
        );
        print_with_os(
            FeedbackVectorRef::object(&MaglevCompilationUnit::feedback(top_level_unit)).deref().base.base,
            StreamScope::stream(tracing_scope),
        );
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
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevMaglevGraphBuilding".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevMaglevGraphBuilding".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        // TODO(victorgomes): These could be initialized inside the graph builder
        // constructor.
        let broker = Graph::broker(graph);
        let local_isolate = JSHeapBroker::local_isolate_or_isolate(broker);
        let compilation_info = Graph::compilation_info(graph);
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                local_isolate,
                MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        phase_result_from_bool(MaglevGraphBuilder::build(graph_builder))
    }
}

pub trait PhaseName: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName for MaglevGraphBuilderPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { MaglevGraphBuilderPhase::phase_name() }
}

impl SynchronizationPointName for MaglevGraphBuilderPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        MaglevGraphBuilderPhase::synchronization_point_name()
    }
}

pub trait Run: Sized {
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult;
}

impl Run for MaglevGraphBuilderPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { MaglevGraphBuilderPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinerPhase {
    pub _empty: u8,
}

impl InlinerPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::Inlining;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevInlining".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        rt::object!(inliner = MaglevInliner::construct(graph));
        phase_result_from_bool(MaglevInliner::run(inliner))
    }
}

impl PhaseName for InlinerPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { InlinerPhase::phase_name() }
}

impl SynchronizationPointName for InlinerPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        InlinerPhase::synchronization_point_name()
    }
}

impl Run for InlinerPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { InlinerPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelerPhase {
    pub _empty: u8,
}

impl LoopPeelerPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::LoopPeeling;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevLoopPeeling".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph, peeled: *mut bool) -> PhaseResult {
        rt::object!(peeler = MaglevLoopPeeler::construct(graph));
        *peeled = MaglevLoopPeeler::run(peeler);
        PhaseResult::Continue
    }
}

pub trait PhaseName_2: Sized {
    unsafe fn phase_name() -> *const i8;
}

pub trait SynchronizationPointName_2: Sized {
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8>;
}

impl PhaseName_2 for LoopPeelerPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { LoopPeelerPhase::phase_name() }
}

impl SynchronizationPointName_2 for LoopPeelerPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        LoopPeelerPhase::synchronization_point_name()
    }
}

pub trait Run_2<T>: Sized {
    unsafe fn run(this: *mut Self, graph: *mut Graph, ranges: *mut T) -> PhaseResult;
}

impl Run_2<bool> for LoopPeelerPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph, peeled: *mut bool) -> PhaseResult {
        LoopPeelerPhase::run(this, graph, peeled)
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
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevTruncation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevTruncation".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        rt::object!(propagate = GraphBackwardProcessor::<PropagateTruncationProcessor>::construct(graph));
        GraphBackwardProcessor::<PropagateTruncationProcessor>::process_graph(propagate, graph);
        // TODO(victorgomes): Support identities to flow to next passes?
        rt::object!(
            GraphProcessor<TruncationProcessor>,
            truncate = GraphProcessor::<TruncationProcessor>::construct::<Graph>(graph)
        );
        GraphProcessor::<TruncationProcessor>::process_graph_truncation_processor(truncate, graph);
        PhaseResult::Continue
    }
}

impl PhaseName for TruncationPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { TruncationPhase::phase_name() }
}

impl SynchronizationPointName for TruncationPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        TruncationPhase::synchronization_point_name()
    }
}

impl Run for TruncationPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { TruncationPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiUntaggingPhase {
    pub _empty: u8,
}

impl PhiUntaggingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::PhiUntagging;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPhiUntagging".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevPhiUntagging".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(representation_selector = MaglevPhiRepresentationSelector::construct(graph));
        let mut processor = GraphProcessorReachableExceptionHandlerTracker::new_maglev_phi_representation_selector(
            tracker,
            representation_selector,
        );
        GraphProcessorReachableExceptionHandlerTracker::process_graph_reachable_exception_handler_tracker(
            &raw mut processor,
            graph,
        );
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::remove_unreachable_blocks(graph);
        }
        PhaseResult::Continue
    }
}

impl PhaseName for PhiUntaggingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PhiUntaggingPhase::phase_name() }
}

impl SynchronizationPointName for PhiUntaggingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PhiUntaggingPhase::synchronization_point_name()
    }
}

impl Run for PhiUntaggingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { PhiUntaggingPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::EscapeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevEscapeAnalysis".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let compilation_info = Graph::compilation_info(graph);
        // TODO(dmercadier): use a proper temporary zone.
        let temp_zone = Graph::zone(graph);
        EscapeAnalysis::run(graph, compilation_info, temp_zone);
        PhaseResult::Continue
    }
}

impl PhaseName for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { EscapeAnalysisPhase::phase_name() }
}

impl SynchronizationPointName for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        EscapeAnalysisPhase::synchronization_point_name()
    }
}

impl Run for EscapeAnalysisPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { EscapeAnalysisPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeAnalysisPhase {
    pub _empty: u8,
}

impl RangeAnalysisPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::RangeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevRangeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevRangeAnalysis".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) -> PhaseResult {
        NodeRanges::process_graph(ranges);
        if (*V8_FLAGS.p()).trace_maglev_range_analysis.to_bool() {
            NodeRanges::print(ranges);
        }
        if (*V8_FLAGS.p()).maglev_range_verification.to_bool() {
            rt::object!(verifier = GraphProcessor::<MaglevRangeVerificationProcessor>::construct_graph(graph, ranges));
            GraphProcessor::<MaglevRangeVerificationProcessor>::process_graph_maglev_range_verification_processor(
                verifier, graph,
            );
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
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPostOptimizer".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevPostOptimizer".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) -> PhaseResult {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, exception_handler_tracker));
        rt::object!(optimizer = MaglevGraphOptimizer::construct(graph, kna_processor, ranges));
        let mut cse = CommonSubexpressionEliminationProcessor::new(kna_processor);
        let mut optimization_pass = GraphProcessor::<
            NodeMultiProcessorMaglevGraphOptimizerRecomputeKnownNodeAspectsProcessor,
        >::new_recompute_known_node_aspects_processor(
            optimizer,
            &raw mut cse,
            exception_handler_tracker,
            kna_processor,
        );
        GraphProcessor::<NodeMultiProcessorMaglevGraphOptimizerRecomputeKnownNodeAspectsProcessor>::process_graph_maglev_graph_optimizer(&raw mut optimization_pass, graph);
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::remove_unreachable_blocks(graph);
        }
        PhaseResult::Continue
    }
}

impl PhaseName_2 for PostOptimizerPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PostOptimizerPhase::phase_name() }
}

impl SynchronizationPointName_2 for PostOptimizerPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PostOptimizerPhase::synchronization_point_name()
    }
}

impl Run_2<NodeRanges> for PostOptimizerPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) -> PhaseResult {
        PostOptimizerPhase::run(this, graph, ranges)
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
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPrePhiUntagging".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevPrePhiUntagging".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        rt::object!(exception_handler_tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, exception_handler_tracker));
        rt::object!(
            optimizer = MaglevGraphOptimizer::construct(
                graph,
                kna_processor,
                /* ranges= */ std::ptr::null_mut::<NodeRanges>()
            )
        );
        rt::local!(
            optimization_pass,
            GraphProcessor<NodeMultiProcessorMaglevGraphOptimizerRecomputePhiUseHintsProcessor>
        );
        {
            rt::temp!(t, RecomputePhiUseHintsProcessor);
            rt::temp!(t_2, BoundsCheckEliminationProcessor);
            RecomputePhiUseHintsProcessor::construct(t.p(), Graph::zone(graph));
            GraphProcessor::<NodeMultiProcessorMaglevGraphOptimizerRecomputePhiUseHintsProcessor>::construct_maglev_graph_optimizer(optimization_pass, optimizer, exception_handler_tracker, kna_processor, t.live(), {
                BoundsCheckEliminationProcessor::construct(t_2.p(), graph);
                t_2.live()
            });
        }
        let _optimization_pass = rt::guard(optimization_pass);
        GraphProcessor::<NodeMultiProcessorMaglevGraphOptimizerRecomputePhiUseHintsProcessor>::process_graph_maglev_graph_optimizer(optimization_pass, graph);
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::remove_unreachable_blocks(graph);
        }
        PhaseResult::Continue
    }
}

impl PhaseName for PrePhiUntaggingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PrePhiUntaggingPhase::phase_name() }
}

impl SynchronizationPointName for PrePhiUntaggingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PrePhiUntaggingPhase::synchronization_point_name()
    }
}

impl Run for PrePhiUntaggingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { PrePhiUntaggingPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostHocPhase {
    pub _empty: u8,
}

impl PostHocPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::AnyUseMarking;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevAnyUseMarking".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevAnyUseMarking".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        if !(*V8_FLAGS.p()).turbolev_escape_analysis.to_bool() {
            // Unwrap deopt frames before escape analysis.
            Graph::unwrap_deopt_frames(graph);
        }
        // Escape analysis.
        rt::local!(processor, GraphProcessorReturnedValueRepresentationSelector);
        {
            rt::temp!(t, AnyUseMarkingProcessor);
            AnyUseMarkingProcessor::construct(t.p(), !(*V8_FLAGS.p()).turbolev_escape_analysis.to_bool());
            GraphProcessorReturnedValueRepresentationSelector::construct_from_any_use_marking_processor(
                processor,
                t.live(),
            );
        }
        let _processor = rt::guard(processor);
        GraphProcessorReturnedValueRepresentationSelector::process_graph_returned_value_representation_selector(
            processor, graph,
        );
        PhaseResult::Continue
    }
}

impl PhaseName for PostHocPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { PostHocPhase::phase_name() }
}

impl SynchronizationPointName for PostHocPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        PostHocPhase::synchronization_point_name()
    }
}

impl Run for PostHocPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { PostHocPhase::run(this, graph) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingPhase {
    pub _empty: u8,
}

impl DeadNodeSweepingPhase {
    pub const PHASE: MaglevPhase = MaglevPhase::DeadNodeSweeping;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevDeadNodeSweeping".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurbolevDeadNodeSweeping".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        // Dead nodes elimination (which, amongst other things, cleans up the left
        // overs of escape analysis).
        let mut processor = GraphProcessor::<DeadNodeSweepingProcessor>::new_2();
        GraphProcessor::<DeadNodeSweepingProcessor>::process_graph_dead_node_sweeping_processor(
            &raw mut processor,
            graph,
        );
        PhaseResult::Continue
    }
}

impl PhaseName for DeadNodeSweepingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { DeadNodeSweepingPhase::phase_name() }
}

impl SynchronizationPointName for DeadNodeSweepingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        DeadNodeSweepingPhase::synchronization_point_name()
    }
}

impl Run for DeadNodeSweepingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, graph: *mut Graph) -> PhaseResult { DeadNodeSweepingPhase::run(this, graph) }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn run<Phase: Copy, const N: u32>(this: *mut Self) -> PhaseResult
    where
        Phase: PhaseName + SynchronizationPointName + Run,
    {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            <Phase as PhaseName>::phase_name(),
        ));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                <Phase as PhaseName>::phase_name()
            )
        );
        let mut phase = rt::room::<Phase>();
        synchronization_point!(<Phase as SynchronizationPointName>::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph))));
        let result = <Phase as Run>::run(&raw mut phase, (*this).graph);
        if matches!(result, PhaseResult::Continue) {
            if Self::should_print_maglev_graph(this, optional::<MaglevPhase>::from_v_2(MaglevPhase::maglev_phase(N))) {
                Self::print_maglev_graph(this, MaglevPhase::maglev_phase(N));
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info.arrow()) {
                print_maglev_graph_as_json((*this).compilation_info.get(), (*this).graph, MaglevPhase::maglev_phase(N));
            }
        }
        result
    }

    pub unsafe fn run_ptr<T: Copy, Phase: Copy, const N: u32>(this: *mut Self, args: *mut *mut T) -> PhaseResult
    where
        Phase: PhaseName_2 + SynchronizationPointName_2 + Run_2<T>,
    {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            <Phase as PhaseName_2>::phase_name(),
        ));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                <Phase as PhaseName_2>::phase_name()
            )
        );
        let mut phase = rt::room::<Phase>();
        synchronization_point!(<Phase as SynchronizationPointName_2>::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph))));
        let result = <Phase as Run_2<T>>::run(&raw mut phase, (*this).graph, *args);
        if matches!(result, PhaseResult::Continue) {
            if Self::should_print_maglev_graph(this, optional::<MaglevPhase>::from_v_2(MaglevPhase::maglev_phase(N))) {
                Self::print_maglev_graph(this, MaglevPhase::maglev_phase(N));
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info.arrow()) {
                print_maglev_graph_as_json((*this).compilation_info.get(), (*this).graph, MaglevPhase::maglev_phase(N));
            }
        }
        result
    }

    pub unsafe fn run_mutrtcvoid(this: *mut Self, args: *mut *mut rt::c_void) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            PostOptimizerPhase::phase_name(),
        ));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                PostOptimizerPhase::phase_name()
            )
        );
        let mut phase = rt::room!(PostOptimizerPhase);
        synchronization_point!(PostOptimizerPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph))));
        let result = PostOptimizerPhase::run(&raw mut phase, (*this).graph, std::ptr::null_mut::<NodeRanges>());
        if matches!(result, PhaseResult::Continue) {
            if Self::should_print_maglev_graph(this, optional::<MaglevPhase>::from_v_2(PostOptimizerPhase::PHASE)) {
                Self::print_maglev_graph(this, PostOptimizerPhase::PHASE);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info.arrow()) {
                print_maglev_graph_as_json((*this).compilation_info.get(), (*this).graph, PostOptimizerPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_node_ranges(this: *mut Self, args: *mut NodeRanges) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data),
            RangeAnalysisPhase::phase_name(),
        ));
        rt::object!(
            origin_scope = NodeOriginTablePhaseScope::construct(
                PipelineData::node_origins((*this).data),
                RangeAnalysisPhase::phase_name()
            )
        );
        let mut phase = rt::room!(RangeAnalysisPhase);
        synchronization_point!(RangeAnalysisPhase::synchronization_point_name());
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph))));
        let result = RangeAnalysisPhase::run(&raw mut phase, (*this).graph, args);
        if matches!(result, PhaseResult::Continue) {
            if Self::should_print_maglev_graph(this, optional::<MaglevPhase>::from_v_2(RangeAnalysisPhase::PHASE)) {
                Self::print_maglev_graph(this, RangeAnalysisPhase::PHASE);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info.arrow()) {
                print_maglev_graph_as_json((*this).compilation_info.get(), (*this).graph, RangeAnalysisPhase::PHASE);
            }
        }
        result
    }

    pub unsafe fn run_2(this: *mut Self) -> optional<*mut Graph> {
        if Self::should_print_maglev_graph(this, optional::<MaglevPhase>::from_nullopt_t_maglev_phase(NULLOPT)) {
            Self::print_bytecode(this);
        }
        (*this).graph = Graph::make((*this).compilation_info.get());
        if matches!(
            Self::run::<MaglevGraphBuilderPhase, { MaglevGraphBuilderPhase::PHASE as u32 }>(this),
            PhaseResult::Abort
        ) {
            return optional::new_4();
        }
        if (*V8_FLAGS.p()).turbolev_non_eager_inlining.to_bool() {
            if matches!(Self::run::<InlinerPhase, { InlinerPhase::PHASE as u32 }>(this), PhaseResult::Abort) {
                return optional::new_4();
            }
        }
        if (*V8_FLAGS.p()).turbolev_non_eager_loop_peeling.to_bool() {
            let mut peeled = false;
            if matches!(
                Self::run_ptr::<bool, LoopPeelerPhase, { LoopPeelerPhase::PHASE as u32 }>(this, &mut &raw mut peeled),
                PhaseResult::Abort
            ) {
                return optional::new_4();
            }
            if peeled {
                if matches!(Self::run_mutrtcvoid(this, &mut std::ptr::null_mut::<rt::c_void>()), PhaseResult::Abort) {
                    return optional::new_4();
                }
            }
        }
        if (*V8_FLAGS.p()).maglev_truncation.to_bool() && Graph::may_have_truncation((*this).graph) {
            if matches!(Self::run::<TruncationPhase, { TruncationPhase::PHASE as u32 }>(this), PhaseResult::Abort) {
                return optional::new_4();
            }
        }
        if (*V8_FLAGS.p()).turbolev_untagged_phis.to_bool() {
            if matches!(
                Self::run::<PrePhiUntaggingPhase, { PrePhiUntaggingPhase::PHASE as u32 }>(this),
                PhaseResult::Abort
            ) {
                return optional::new_4();
            }
            if matches!(Self::run::<PhiUntaggingPhase, { PhiUntaggingPhase::PHASE as u32 }>(this), PhaseResult::Abort) {
                return optional::new_4();
            }
        }
        if (*V8_FLAGS.p()).maglev_range_analysis.to_bool() {
            let mut ranges = NodeRanges::new((*this).graph);
            if matches!(Self::run_node_ranges(this, &raw mut ranges), PhaseResult::Abort) {
                return optional::new_4();
            }
            if matches!(
                Self::run_ptr::<NodeRanges, PostOptimizerPhase, { PostOptimizerPhase::PHASE as u32 }>(
                    this,
                    &mut &raw mut ranges
                ),
                PhaseResult::Abort
            ) {
                return optional::new_4();
            }
        }
        if (*V8_FLAGS.p()).turbolev_escape_analysis.to_bool() {
            // TODO(dmercadier): it would make sense to run this before Phi untagging so
            // that Phi untagging can untag the Phis created by Escape Analysis.
            if matches!(
                Self::run::<EscapeAnalysisPhase, { EscapeAnalysisPhase::PHASE as u32 }>(this),
                PhaseResult::Abort
            ) {
                return optional::new_4();
            }
            // TODO(dmercadier): can we run this PostOptimizerPhase as part of the
            // Elider phase of escape analysis?
            if matches!(Self::run_mutrtcvoid(this, &mut std::ptr::null_mut::<rt::c_void>()), PhaseResult::Abort) {
                return optional::new_4();
            }
        }
        if matches!(Self::run::<PostHocPhase, { PostHocPhase::PHASE as u32 }>(this), PhaseResult::Abort) {
            return optional::new_4();
        }
        if matches!(
            Self::run::<DeadNodeSweepingPhase, { DeadNodeSweepingPhase::PHASE as u32 }>(this),
            PhaseResult::Abort
        ) {
            return optional::new_4();
        }
        if (*V8_FLAGS.p()).print_turbolev_inline_functions.to_bool() {
            Self::print_inlining_tree_debug_info(this);
        }
        optional::from_v_ref((*this).graph)
    }
}
