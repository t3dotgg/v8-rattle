// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-frontend-pipeline.cc, src/compiler/turboshaft/turbolev-frontend-pipeline.h

use crate::imports::strcmp;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::ctype::tolower;
use crate::lib::iomanip::__Cr_setprecision_i32_62ece;
use crate::lib::ios::{defaultfloat, fixed, ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, string,
};
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackVectorRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTable_PhaseScope;
use crate::src::compiler::pipeline_statistics::PhaseScope;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::base::logging::CmpEQImpl_u16_usize;
use crate::src::copies::lib::__algorithm::remove_if::remove_if___wrap_iter_i8_ptr_Lambda;
use crate::src::copies::lib::__algorithm::transform::transform_3db2;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_MaglevCompilationInfo;
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_Graph_ptr, optional_MaglevPhase,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::diagnostics::code_tracer::CodeTracer_StreamScope;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, InliningTreeDebugInfo};
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_graph_printer::PrintGraph;
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor_PropagateTruncationProcessor, GraphProcessor_85bb, GraphProcessor_DeadNodeSweepingProcessor,
    GraphProcessor_MaglevRangeVerificationProcessor, GraphProcessor_TruncationProcessor, GraphProcessor_dcf7,
    GraphProcessor_f0e2, GraphProcessor_f95c,
};
use crate::src::maglev::maglev_graph_serializer::PrintMaglevGraphAsJSON;
use crate::src::maglev::maglev_inlining::MaglevInliner;
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler;
use crate::src::maglev::maglev_phase::{
    MaglevPhase, PhaseName, kAnyUseMarking, kDeadNodeSweeping, kEscapeAnalysis, kInlining, kLoopPeeling,
    kMaglevGraphBuilding, kPhiUntagging, kPostOptimizer, kPrePhiUntagging, kRangeAnalysis, kTruncation,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    AnyUseMarkingProcessor, BoundsCheckEliminationProcessor, CommonSubexpressionEliminationProcessor_f600,
    ReachableExceptionHandlerTracker, RecomputePhiUseHintsProcessor,
};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::turbolev_escape_analysis::EscapeAnalysis;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged_impl::Print_1_usize_ostream_ref;
use crate::src::zone::zone_containers::ZoneVector_InliningTreeDebugInfo_ptr;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub type PhaseResult = i32;
pub mod phase_result {
    pub const kContinue: i32 = 0;
    pub const kAbort: i32 = 1;
}

#[inline]
pub unsafe fn PhaseResultFromBool(success: bool) -> PhaseResult {
    if success { phase_result::kContinue } else { phase_result::kAbort }
}

pub unsafe fn NormalizePhaseName(ret: *mut string, str_: *mut string) {
    string::erase___wrap_iter_const_i8_ptr(
        str_,
        __wrap_iter_const_i8_ptr::new_i8_ptr_0(remove_if___wrap_iter_i8_ptr_Lambda(
            string::begin(str_),
            string::end(str_),
            NormalizePhaseName_Lambda_61 { _empty: 0 },
        )),
        __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(str_)),
    );
    transform_3db2(
        string::begin(str_),
        string::end(str_),
        string::begin(str_),
        NormalizePhaseName_Lambda_64 { _empty: 0 },
    );
    string::__Cr_ctor_string_ref_c350e(ret, str_);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizePhaseName_Lambda_61 {
    pub _empty: u8,
}

impl NormalizePhaseName_Lambda_61 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 == b'-' || c as u8 == b' ' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizePhaseName_Lambda_64 {
    pub _empty: u8,
}

impl NormalizePhaseName_Lambda_64 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { tolower(c as i32) }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn TurbolevPhaseMatchesFilter(this: *mut Self, phase: MaglevPhase) -> bool {
        if (*v8_flags.p()).turbolev_phase_filter.value().is_null() {
            return true;
        }
        if strcmp((*v8_flags.p()).turbolev_phase_filter.value(), c"*".as_ptr()) == 0 {
            return true;
        }
        let mut phase_name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), PhaseName(phase), rt::zeroed!(allocator_i8));
            NormalizePhaseName(&raw mut phase_name, t_1.live());
        }
        let _phase_name = rt::guard(&raw mut phase_name);
        rt::large!(ss, stringstream);
        {
            rt::temp!(t_2, string);
            string::ctor_0(t_2.p(), (*v8_flags.p()).turbolev_phase_filter.value(), rt::zeroed!(allocator_i8));
            stringstream::__Cr_ctor_string_ref_u32_119fb(ss, t_2.live(), ios_base::out | ios_base::in_);
        }
        let _ss = rt::guard(ss);
        let mut token = rt::room!(string);
        string::ctor(&raw mut token);
        let _token = rt::guard(&raw mut token);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8_i8(ss as *mut istream, &raw mut token, b',' as i8),
            -3,
        )) {
            if {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                NormalizePhaseName(t_3.p(), {
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const token);
                    t_4.live()
                });
                string::find_string_ref(&raw const phase_name, t_3.live(), 0) != usize::MAX
            } {
                return true;
            }
        }
        false
    }

    pub unsafe fn ctor(this: *mut Self, data: *mut PipelineData, linkage: *mut Linkage) {
        (*this).data_ = data;
        (*this).compilation_info_ = {
            rt::temp!(t_1, string);
            MaglevCompilationInfo::NewForTurbolev(
                PipelineData::isolate(data),
                PipelineData::broker(data),
                OptimizedCompilationInfo::closure(PipelineData::info(data)),
                OptimizedCompilationInfo::shared_info(PipelineData::info(data)),
                OptimizedCompilationInfo::bytecode_array(PipelineData::info(data)),
                OptimizedCompilationInfo::osr_offset(PipelineData::info(data)),
                OptimizedCompilationInfo::function_context_specializing(PipelineData::info(data)),
                {
                    string::__Cr_ctor_string_ref_366d5(
                        t_1.p(),
                        OptimizedCompilationInfo::debug_name(PipelineData::info(data)),
                    );
                    t_1.live()
                },
            )
        };
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_u16_usize(
            MaglevCompilationUnit::parameter_count(MaglevCompilationInfo::toplevel_compilation_unit(
                (*this).compilation_info_.op_arrow(),
            )),
            CallDescriptor::ParameterSlotCount(Linkage::GetIncomingDescriptor(linkage)),
        );
        rt::check!(_cmp, V8_Fatal, c"compilation_info_->toplevel_compilation_unit()->parameter_count() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
        // We always create a MaglevGraphLabeller in order to record source positions.
        // TODO(victorgomes): Investigate support for Turbolev without
        // MaglevGraphLabeller
        MaglevCompilationInfo::set_graph_labeller(
            (*this).compilation_info_.op_arrow(),
            rt::new_at(
                rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                MaglevGraphLabeller::new(),
            ),
        );
        MaglevCompilationInfo::set_optimization_id(
            (*this).compilation_info_.op_arrow(),
            OptimizedCompilationInfo::optimization_id(PipelineData::info(data)),
        );
    }

    pub unsafe fn PrintMaglevGraph(this: *mut Self, phase: MaglevPhase) {
        let code_tracer = PipelineData::GetCodeTracer((*this).data_);
        rt::large!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"\n----- ".as_ptr()),
                    PhaseName(phase),
                ),
                c" -----".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
        PrintGraph(CodeTracer_StreamScope::stream(tracing_scope), (*this).graph_, phase);
    }
}

pub unsafe fn PrintInliningTree_JSHeapBroker_ptr(
    os: *mut ostream,
    broker: *mut JSHeapBroker,
    node: *mut InliningTreeDebugInfo,
    prefix: *const string,
    is_last: bool,
) {
    let details = (*node).details;
    let max_budget: i32 = (*if (*details).is_small_function {
        &raw mut (*v8_flags.p()).max_inlined_bytecode_size_small_total
    } else {
        &raw mut (*v8_flags.p()).max_inlined_bytecode_size_cumulative
    })
    .to_i32();
    let freq = (*details).call_frequency as f64;
    let length = BytecodeArrayRef::length(&SharedFunctionInfoRef::GetBytecodeArray(&raw const (*node).shared, broker));
    let mut loop_details = rt::room!(string);
    string::ctor_0(&raw mut loop_details, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    let _loop_details = rt::guard(&raw mut loop_details);
    if (*details).peeled_iteration_count > 0 {
        if (*v8_flags.p()).maglev_optimistic_peeled_loops.to_bool() && (*(*node).details).peeled_iteration_count == 1 {
            string::op_assign_i8_ptr(&raw mut loop_details, c" (speel)".as_ptr());
        } else {
            string::op_assign_i8_ptr(&raw mut loop_details, c" (peel)".as_ptr());
        }
    }
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[90m".as_ptr() } else { rt::EMPTY.as_ptr() }), prefix), if is_last { c"└".as_ptr() as *const [i8; 4] } else { c"├".as_ptr() as *const [i8; 4] } as *const i8), if ZoneVector_InliningTreeDebugInfo_ptr::empty(&raw const (*node).children) { c"──".as_ptr() as *const [i8; 7] } else { c"┬─".as_ptr() as *const [i8; 7] } as *const i8), if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[0m".as_ptr() } else { rt::EMPTY.as_ptr() }), c" ".as_ptr()), (*node).order), if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[90m".as_ptr() } else { rt::EMPTY.as_ptr() }), c" (".as_ptr()), (*node).budget), c"/".as_ptr()), max_budget), c")".as_ptr()), if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[0m".as_ptr() } else { rt::EMPTY.as_ptr() }), c" ".as_ptr()), if (*details).is_eager_inline { c"⚡ ".as_ptr() } else { c"   ".as_ptr() }), &Brief::new_1(SharedFunctionInfoRef::object(&raw const (*node).shared).op_deref().base.base)), if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[91m".as_ptr() } else { rt::EMPTY.as_ptr() }), {
            if (*details).loop_depth > 0 {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c" ↺".as_ptr(), {
                    to_string_i32(t_2.p(), (*details).loop_depth);
                    t_2.live()
                });
            } else {
                string::ctor_0(t_1.p(), c"  ".as_ptr(), rt::zeroed!(allocator_i8));
            }
            t_1.live()
        }), &raw const loop_details), if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[0m".as_ptr() } else { rt::EMPTY.as_ptr() })
    };
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            os,
            if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[90m".as_ptr() } else { rt::EMPTY.as_ptr() },
        ),
        c" (f:".as_ptr(),
    );
    if freq >= 1000.0 {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(
                op_shl_i8_char_traits_i8(
                    ostream::__Cr_op_shl_fn_912af(os, Some(fixed)),
                    __Cr_setprecision_i32_62ece(1),
                ),
                freq / 1000.0,
            ),
            c"k".as_ptr(),
        );
    } else {
        ostream::op_shl_f64(ostream::__Cr_op_shl_fn_912af(os, Some(defaultfloat)), freq);
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", l:".as_ptr()), length),
            c")\n".as_ptr(),
        ),
        if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[0m".as_ptr() } else { rt::EMPTY.as_ptr() },
    );
    let mut new_prefix = rt::room!(string);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
        &raw mut new_prefix,
        prefix,
        if is_last { c" ".as_ptr() } else { c"│".as_ptr() },
    );
    let _new_prefix = rt::guard(&raw mut new_prefix);
    let mut i: usize = 0;
    while i < ZoneVector_InliningTreeDebugInfo_ptr::size(&raw const (*node).children) {
        PrintInliningTree_JSHeapBroker_ptr(
            os,
            broker,
            *ZoneVector_InliningTreeDebugInfo_ptr::op_index(&raw mut (*node).children, i),
            &raw const new_prefix,
            i == ZoneVector_InliningTreeDebugInfo_ptr::size(&raw const (*node).children).wrapping_sub(1),
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn PrintInliningTree(os: *mut ostream, graph: *mut Graph) {
    let root = Graph::inlining_tree_debug_info(graph);
    if root.is_null() {
        return;
    }
    op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"🧩 Functions inlined into ".as_ptr()),
        &Brief::new_1(SharedFunctionInfoRef::object(&raw const (*root).shared).op_deref().base.base),
    );
    if Graph::is_osr(graph) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[91m".as_ptr() } else { rt::EMPTY.as_ptr() },
                ),
                c" (OSR)".as_ptr(),
            ),
            if (*v8_flags.p()).log_colour.to_bool() { c"\x1b[0m".as_ptr() } else { rt::EMPTY.as_ptr() },
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    let mut i: usize = 0;
    while i < ZoneVector_InliningTreeDebugInfo_ptr::size(&raw const (*root).children) {
        {
            rt::temp!(t_1, string);
            PrintInliningTree_JSHeapBroker_ptr(
                os,
                Graph::broker(graph),
                *ZoneVector_InliningTreeDebugInfo_ptr::op_index(&raw mut (*root).children, i),
                {
                    string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                i == ZoneVector_InliningTreeDebugInfo_ptr::size(&raw const (*root).children).wrapping_sub(1),
            );
        }
        i = i.wrapping_add(1);
    }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn PrintInliningTreeDebugInfo(this: *mut Self) {
        if !SharedFunctionInfo::PassesFilter(
            OptimizedCompilationInfo::shared_info(PipelineData::info((*this).data_)).op_arrow().op_arrow(),
            (*v8_flags.p()).trace_turbo_filter.to_i8_ptr(),
        ) {
            return;
        }
        let code_tracer = PipelineData::GetCodeTracer((*this).data_);
        rt::large!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        PrintInliningTree(CodeTracer_StreamScope::stream(tracing_scope), (*this).graph_);
    }

    pub unsafe fn PrintBytecode(this: *mut Self) {
        let top_level_unit = MaglevCompilationInfo::toplevel_compilation_unit((*this).compilation_info_.op_arrow());
        let code_tracer = PipelineData::GetCodeTracer((*this).data_);
        rt::large!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                CodeTracer_StreamScope::stream(tracing_scope),
                c"\n----- Bytecode before MaglevGraphBuilding -----\n".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
        ostream::__Cr_op_shl_fn_54236(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"Function: ".as_ptr()),
                &Brief::new_1(
                    MaglevCompilationInfo::toplevel_function((*this).compilation_info_.op_arrow()).op_deref().base.base,
                ),
            ),
            Some(endl_i8_char_traits_i8),
        );
        BytecodeArray::Disassemble_Handle_BytecodeArray(
            BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(top_level_unit)),
            CodeTracer_StreamScope::stream(tracing_scope),
        );
        Print_1_usize_ostream_ref(
            FeedbackVectorRef::object(&MaglevCompilationUnit::feedback(top_level_unit)).op_deref().base.base,
            CodeTracer_StreamScope::stream(tracing_scope),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphBuilderPhase {
    pub _empty: u8,
}

impl MaglevGraphBuilderPhase {
    pub const phase: MaglevPhase = kMaglevGraphBuilding;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevMaglevGraphBuilding".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevMaglevGraphBuilding".as_ptr(), __size_: 27 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        // TODO(victorgomes): These could be initialized inside the graph builder
        // constructor.
        let broker = Graph::broker(graph);
        let local_isolate = JSHeapBroker::local_isolate_or_isolate(broker);
        let compilation_info = Graph::compilation_info(graph);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            local_isolate,
            MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        PhaseResultFromBool(MaglevGraphBuilder::Build(graph_builder))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinerPhase {
    pub _empty: u8,
}

impl InlinerPhase {
    pub const phase: MaglevPhase = kInlining;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevInlining".as_ptr(), __size_: 16 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let mut inliner = rt::room!(MaglevInliner);
        MaglevInliner::ctor(&raw mut inliner, graph);
        let _inliner = rt::guard(&raw mut inliner);
        PhaseResultFromBool(MaglevInliner::Run(&raw mut inliner))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelerPhase {
    pub _empty: u8,
}

impl LoopPeelerPhase {
    pub const phase: MaglevPhase = kLoopPeeling;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevLoopPeeling".as_ptr(), __size_: 19 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph, peeled: *mut bool) -> PhaseResult {
        let mut peeler = rt::room!(MaglevLoopPeeler);
        MaglevLoopPeeler::ctor(&raw mut peeler, graph);
        let _peeler = rt::guard(&raw mut peeler);
        *peeled = MaglevLoopPeeler::Run(&raw mut peeler);
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncationPhase {
    pub _empty: u8,
}

impl TruncationPhase {
    pub const phase: MaglevPhase = kTruncation;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevTruncation".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevTruncation".as_ptr(), __size_: 18 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let mut propagate = rt::room!(GraphBackwardProcessor_PropagateTruncationProcessor);
        GraphBackwardProcessor_PropagateTruncationProcessor::ctor_Graph_ptr_ref(&raw mut propagate, graph);
        let _propagate = rt::guard(&raw mut propagate);
        GraphBackwardProcessor_PropagateTruncationProcessor::ProcessGraph(&raw mut propagate, graph);
        // TODO(victorgomes): Support identities to flow to next passes?
        rt::large!(truncate, GraphProcessor_TruncationProcessor);
        GraphProcessor_TruncationProcessor::ctor_Graph_ptr_ref(truncate, graph);
        let _truncate = rt::guard(truncate);
        GraphProcessor_TruncationProcessor::ProcessGraph(truncate, graph);
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiUntaggingPhase {
    pub _empty: u8,
}

impl PhiUntaggingPhase {
    pub const phase: MaglevPhase = kPhiUntagging;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPhiUntagging".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevPhiUntagging".as_ptr(), __size_: 20 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(representation_selector, MaglevPhiRepresentationSelector);
        MaglevPhiRepresentationSelector::ctor(representation_selector, graph);
        let _representation_selector = rt::guard(representation_selector);
        let mut processor = GraphProcessor_f95c::new_cbc7(&raw mut tracker, representation_selector);
        GraphProcessor_f95c::ProcessGraph(&raw mut processor, graph);
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::RemoveUnreachableBlocks(graph);
        }
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    pub const phase: MaglevPhase = kEscapeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevEscapeAnalysis".as_ptr(), __size_: 22 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let compilation_info = Graph::compilation_info(graph);
        // TODO(dmercadier): use a proper temporary zone.
        let temp_zone = Graph::zone(graph);
        EscapeAnalysis::Run(graph, compilation_info, temp_zone);
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeAnalysisPhase {
    pub _empty: u8,
}

impl RangeAnalysisPhase {
    pub const phase: MaglevPhase = kRangeAnalysis;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevRangeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevRangeAnalysis".as_ptr(), __size_: 21 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) -> PhaseResult {
        NodeRanges::ProcessGraph(ranges);
        if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            NodeRanges::Print(ranges);
        }
        if (*v8_flags.p()).maglev_range_verification.to_bool() {
            rt::large!(verifier, GraphProcessor_MaglevRangeVerificationProcessor);
            GraphProcessor_MaglevRangeVerificationProcessor::ctor_Graph_ptr_ref_NodeRanges_ptr(verifier, graph, ranges);
            let _verifier = rt::guard(verifier);
            GraphProcessor_MaglevRangeVerificationProcessor::ProcessGraph(verifier, graph);
        }
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostOptimizerPhase {
    pub _empty: u8,
}

impl PostOptimizerPhase {
    pub const phase: MaglevPhase = kPostOptimizer;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPostOptimizer".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevPostOptimizer".as_ptr(), __size_: 21 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) -> PhaseResult {
        let mut exception_handler_tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut exception_handler_tracker, graph);
        let _exception_handler_tracker = rt::guard(&raw mut exception_handler_tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut exception_handler_tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, ranges);
        let _optimizer = rt::guard(optimizer);
        let mut cse = CommonSubexpressionEliminationProcessor_f600::new(kna_processor);
        let mut optimization_pass =
            GraphProcessor_f0e2::new_3572(optimizer, &raw mut cse, &raw mut exception_handler_tracker, kna_processor);
        GraphProcessor_f0e2::ProcessGraph(&raw mut optimization_pass, graph);
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::RemoveUnreachableBlocks(graph);
        }
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePhiUntaggingPhase {
    pub _empty: u8,
}

impl PrePhiUntaggingPhase {
    pub const phase: MaglevPhase = kPrePhiUntagging;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevPrePhiUntagging".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevPrePhiUntagging".as_ptr(), __size_: 23 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        let mut exception_handler_tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut exception_handler_tracker, graph);
        let _exception_handler_tracker = rt::guard(&raw mut exception_handler_tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut exception_handler_tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(optimization_pass, GraphProcessor_dcf7);
        {
            rt::temp!(t_1, RecomputePhiUseHintsProcessor);
            rt::temp!(t_2, BoundsCheckEliminationProcessor);
            RecomputePhiUseHintsProcessor::ctor(t_1.p(), Graph::zone(graph));
            GraphProcessor_dcf7::ctor_5c3a(
                optimization_pass,
                optimizer,
                &raw mut exception_handler_tracker,
                kna_processor,
                t_1.live(),
                {
                    BoundsCheckEliminationProcessor::ctor(t_2.p(), graph);
                    t_2.live()
                },
            );
        }
        let _optimization_pass = rt::guard(optimization_pass);
        GraphProcessor_dcf7::ProcessGraph(optimization_pass, graph);
        // Remove unreachable blocks if we have any.
        if Graph::may_have_unreachable_blocks(graph) {
            Graph::RemoveUnreachableBlocks(graph);
        }
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostHocPhase {
    pub _empty: u8,
}

impl PostHocPhase {
    pub const phase: MaglevPhase = kAnyUseMarking;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevAnyUseMarking".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevAnyUseMarking".as_ptr(), __size_: 21 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        if !(*v8_flags.p()).turbolev_escape_analysis.to_bool() {
            // Unwrap deopt frames before escape analysis.
            Graph::UnwrapDeoptFrames(graph);
        }
        // Escape analysis.
        rt::large!(processor, GraphProcessor_85bb);
        {
            rt::large_temp!(t_1, AnyUseMarkingProcessor);
            AnyUseMarkingProcessor::ctor(t_1.p(), !(*v8_flags.p()).turbolev_escape_analysis.to_bool());
            GraphProcessor_85bb::ctor_AnyUseMarkingProcessor(processor, t_1.live());
        }
        let _processor = rt::guard(processor);
        GraphProcessor_85bb::ProcessGraph(processor, graph);
        phase_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadNodeSweepingPhase {
    pub _empty: u8,
}

impl DeadNodeSweepingPhase {
    pub const phase: MaglevPhase = kDeadNodeSweeping;

    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurbolevDeadNodeSweeping".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurbolevDeadNodeSweeping".as_ptr(), __size_: 24 }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, graph: *mut Graph) -> PhaseResult {
        // Dead nodes elimination (which, amongst other things, cleans up the left
        // overs of escape analysis).
        let mut processor = GraphProcessor_DeadNodeSweepingProcessor::new();
        GraphProcessor_DeadNodeSweepingProcessor::ProcessGraph(&raw mut processor, graph);
        phase_result::kContinue
    }
}

impl TurbolevFrontendPipeline {
    pub unsafe fn Run_DeadNodeSweepingPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            DeadNodeSweepingPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            DeadNodeSweepingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(DeadNodeSweepingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            DeadNodeSweepingPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = DeadNodeSweepingPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(DeadNodeSweepingPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, DeadNodeSweepingPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, DeadNodeSweepingPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_EscapeAnalysisPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            EscapeAnalysisPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            EscapeAnalysisPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(EscapeAnalysisPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            EscapeAnalysisPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = EscapeAnalysisPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(EscapeAnalysisPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, EscapeAnalysisPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, EscapeAnalysisPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_InlinerPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(PipelineData::pipeline_statistics((*this).data_), InlinerPhase::phase_name()));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            InlinerPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(InlinerPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            InlinerPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = InlinerPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new_MaglevPhase_ref_0(InlinerPhase::phase)) {
                Self::PrintMaglevGraph(this, InlinerPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, InlinerPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_LoopPeelerPhase_bool_ptr(this: *mut Self, args: *mut *mut bool) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            LoopPeelerPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            LoopPeelerPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(LoopPeelerPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopPeelerPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = LoopPeelerPhase::Run(&raw mut phase, (*this).graph_, *args);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new_MaglevPhase_ref_0(LoopPeelerPhase::phase)) {
                Self::PrintMaglevGraph(this, LoopPeelerPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, LoopPeelerPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_MaglevGraphBuilderPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            MaglevGraphBuilderPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            MaglevGraphBuilderPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(MaglevGraphBuilderPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            MaglevGraphBuilderPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = MaglevGraphBuilderPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(MaglevGraphBuilderPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, MaglevGraphBuilderPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, MaglevGraphBuilderPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_PhiUntaggingPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            PhiUntaggingPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PhiUntaggingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PhiUntaggingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PhiUntaggingPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = PhiUntaggingPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new_MaglevPhase_ref_0(PhiUntaggingPhase::phase))
            {
                Self::PrintMaglevGraph(this, PhiUntaggingPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, PhiUntaggingPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_PostHocPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope =
            rt::scoped(PhaseScope::new(PipelineData::pipeline_statistics((*this).data_), PostHocPhase::phase_name()));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PostHocPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PostHocPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PostHocPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = PostHocPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new_MaglevPhase_ref_0(PostHocPhase::phase)) {
                Self::PrintMaglevGraph(this, PostHocPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, PostHocPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_PostOptimizerPhase_mutrtcvoid(this: *mut Self, args: *mut *mut rt::c_void) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            PostOptimizerPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PostOptimizerPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PostOptimizerPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PostOptimizerPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = PostOptimizerPhase::Run(&raw mut phase, (*this).graph_, std::ptr::null_mut::<NodeRanges>());
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(PostOptimizerPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, PostOptimizerPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, PostOptimizerPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_2c27(this: *mut Self, args: *mut *mut NodeRanges) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            PostOptimizerPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PostOptimizerPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PostOptimizerPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PostOptimizerPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = PostOptimizerPhase::Run(&raw mut phase, (*this).graph_, *args);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(PostOptimizerPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, PostOptimizerPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, PostOptimizerPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_PrePhiUntaggingPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            PrePhiUntaggingPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            PrePhiUntaggingPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(PrePhiUntaggingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PrePhiUntaggingPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = PrePhiUntaggingPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(PrePhiUntaggingPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, PrePhiUntaggingPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, PrePhiUntaggingPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_61c6(this: *mut Self, args: *mut NodeRanges) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            RangeAnalysisPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            RangeAnalysisPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(RangeAnalysisPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            RangeAnalysisPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = RangeAnalysisPhase::Run(&raw mut phase, (*this).graph_, args);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(
                this,
                optional_MaglevPhase::new_MaglevPhase_ref_0(RangeAnalysisPhase::phase),
            ) {
                Self::PrintMaglevGraph(this, RangeAnalysisPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, RangeAnalysisPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run_TruncationPhase(this: *mut Self) -> PhaseResult {
        let _phase_scope = rt::scoped(PhaseScope::new(
            PipelineData::pipeline_statistics((*this).data_),
            TruncationPhase::phase_name(),
        ));
        let mut origin_scope = rt::room!(NodeOriginTable_PhaseScope);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut origin_scope,
            PipelineData::node_origins((*this).data_),
            TruncationPhase::phase_name(),
        );
        let _origin_scope = rt::guard(&raw mut origin_scope);
        let mut phase = rt::room!(TruncationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TruncationPhase::synchronization_point_name(),
        );
        // Covers phases that don't go through maglev::GraphProcessor.
        LocalHeap::Safepoint(LocalIsolate::heap(JSHeapBroker::local_isolate_or_isolate(Graph::broker((*this).graph_))));
        let result = TruncationPhase::Run(&raw mut phase, (*this).graph_);
        if result == phase_result::kContinue {
            if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new_MaglevPhase_ref_0(TruncationPhase::phase)) {
                Self::PrintMaglevGraph(this, TruncationPhase::phase);
            }
            if MaglevCompilationInfo::trace_json_enabled((*this).compilation_info_.op_arrow()) {
                PrintMaglevGraphAsJSON((*this).compilation_info_.get(), (*this).graph_, TruncationPhase::phase);
            }
        }
        result
    }

    pub unsafe fn Run(this: *mut Self) -> optional_Graph_ptr {
        if Self::ShouldPrintMaglevGraph(this, optional_MaglevPhase::new(nullopt)) {
            Self::PrintBytecode(this);
        }
        (*this).graph_ = Graph::New((*this).compilation_info_.get());
        if Self::Run_MaglevGraphBuilderPhase(this) == phase_result::kAbort {
            return optional_Graph_ptr::new();
        }
        if (*v8_flags.p()).turbolev_non_eager_inlining.to_bool() {
            if Self::Run_InlinerPhase(this) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
        }
        if (*v8_flags.p()).turbolev_non_eager_loop_peeling.to_bool() {
            let mut peeled: bool = false;
            if Self::Run_LoopPeelerPhase_bool_ptr(this, &mut &raw mut peeled) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
            if peeled {
                if Self::Run_PostOptimizerPhase_mutrtcvoid(this, &mut std::ptr::null_mut::<rt::c_void>())
                    == phase_result::kAbort
                {
                    return optional_Graph_ptr::new();
                }
            }
        }
        if (*v8_flags.p()).maglev_truncation.to_bool() && Graph::may_have_truncation((*this).graph_) {
            if Self::Run_TruncationPhase(this) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
        }
        if (*v8_flags.p()).turbolev_untagged_phis.to_bool() {
            if Self::Run_PrePhiUntaggingPhase(this) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
            if Self::Run_PhiUntaggingPhase(this) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
        }
        if (*v8_flags.p()).maglev_range_analysis.to_bool() {
            let mut ranges = NodeRanges::new((*this).graph_);
            if Self::Run_61c6(this, &raw mut ranges) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
            if Self::Run_2c27(this, &mut &raw mut ranges) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
        }
        if (*v8_flags.p()).turbolev_escape_analysis.to_bool() {
            if Self::Run_EscapeAnalysisPhase(this) == phase_result::kAbort {
                return optional_Graph_ptr::new();
            }
            if Self::Run_PostOptimizerPhase_mutrtcvoid(this, &mut std::ptr::null_mut::<rt::c_void>())
                == phase_result::kAbort
            {
                return optional_Graph_ptr::new();
            }
        }
        if Self::Run_PostHocPhase(this) == phase_result::kAbort {
            return optional_Graph_ptr::new();
        }
        if Self::Run_DeadNodeSweepingPhase(this) == phase_result::kAbort {
            return optional_Graph_ptr::new();
        }
        if (*v8_flags.p()).print_turbolev_inline_functions.to_bool() {
            Self::PrintInliningTreeDebugInfo(this);
        }
        optional_Graph_ptr::new_Graph_ptr_ref_0((*this).graph_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevFrontendPipeline {
    pub data_: *mut PipelineData,
    pub compilation_info_: unique_ptr_MaglevCompilationInfo,
    pub graph_: *mut Graph,
}

impl rt::Destroy for TurbolevFrontendPipeline {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurbolevFrontendPipeline) { TurbolevFrontendPipeline::dtor(this) }
}

impl TurbolevFrontendPipeline {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_MaglevCompilationInfo::dtor(&raw mut (*this).compilation_info_); }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info_.op_arrow())
    }

    #[inline]
    pub unsafe fn ShouldPrintMaglevGraph(this: *mut Self, mut phase: optional_MaglevPhase) -> bool {
        if !OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info((*this).data_))
            && !(*v8_flags.p()).print_turbolev_frontend.to_bool()
        {
            return false;
        }
        if phase.base.base.base.base.base.has_value()
            && !Self::TurbolevPhaseMatchesFilter(this, *optional_MaglevPhase::value(&raw mut phase))
        {
            return false;
        }
        true
    }
}
