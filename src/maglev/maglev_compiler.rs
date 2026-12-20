// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compiler.cc, src/maglev/maglev-compiler.h

use crate::imports::cout;
use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::ios::ios_base;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::bailout_reason::bailout_reason;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackVectorRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_4773, unique_ptr_MaglevCodeGenerator};
use crate::src::copies::lib::__optional::optional::{optional_CodeKind, optional_MaglevGraphLabellerScope};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__utility::pair::pair_MaybeHandle_Code_BailoutReason;
use crate::src::diagnostics::code_tracer::CodeTracer_StreamScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_SharedFunctionInfo, Handle_Code, direct_handle_Script_Tagged_Script_LocalIsolate_ptr_145,
};
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor_PropagateTruncationProcessor, GraphProcessor_39ed, GraphProcessor_8e9d,
    GraphProcessor_TruncationProcessor, GraphProcessor_f95c,
};
use crate::src::maglev::maglev_graph_serializer::{
    FinalizeMaglevLogging, JsonPrintFunctionSource, MaglevJsonFile, PrintMaglevGraphAsJSON,
};
use crate::src::maglev::maglev_inlining::MaglevInliner;
use crate::src::maglev::maglev_phase::{
    MaglevPhase, PhaseName, kAnyUseMarking, kDeadNodeSweeping, kInlining, kMaglevGraphBuilding, kPhiUntagging,
    kRegAlloc, kTruncation, kTruncationPropagation,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor;
use crate::src::maglev::maglev_regalloc::{RegallocBlockInfo, StraightForwardRegisterAllocator};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::Cast_Script_HeapObject_Tagged;
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged_impl::{Print_1_usize, Print_1_usize_ostream_ref};
use crate::src::utils::utils::BytecodeOffset;

pub const kMaxStackSlots: u32 = (4 * KB / kSystemPointerSize) as u32;

pub unsafe fn PrintGraph(graph: *mut Graph, condition: bool, phase: MaglevPhase) {
    let info = Graph::compilation_info(graph);
    if condition && MaglevCompilationInfo::is_tracing_enabled(info) {
        let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(
            &raw mut unparked_scope,
            JSHeapBroker::local_isolate(Graph::broker(graph)),
            true,
        );
        let _unparked_scope = rt::guard(&raw mut unparked_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n----- ".as_ptr()),
                    PhaseName(phase),
                ),
                c" -----".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
        crate::src::maglev::maglev_graph_printer::PrintGraph(cout.p(), graph, phase);
    }
    if MaglevCompilationInfo::trace_json_enabled(info) {
        let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(
            &raw mut unparked_scope,
            JSHeapBroker::local_isolate(Graph::broker(graph)),
            true,
        );
        let _unparked_scope_2 = rt::guard(&raw mut unparked_scope);
        PrintMaglevGraphAsJSON(info, graph, phase);
    }
}

pub unsafe fn PrintAndVerify(graph: *mut Graph, printing_condition: bool, phase: MaglevPhase) {
    PrintGraph(graph, printing_condition, phase);
}

impl MaglevCompiler {
    // static
    pub unsafe fn Compile(local_isolate: *mut LocalIsolate, compilation_info: *mut MaglevCompilationInfo) -> bool {
        MaglevCompilationInfo::set_optimization_id(compilation_info, LocalIsolate::NextOptimizationId(local_isolate));
        let mut graph_labeller_scope = optional_MaglevGraphLabellerScope::new();
        let _graph_labeller_scope = rt::guard(&raw mut graph_labeller_scope);
        let graph = Graph::New(compilation_info);
        let enable_labeller: bool = MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
            || MaglevCompilationInfo::collect_source_positions(compilation_info)
            || FlagValues::code_comments.to_bool();
        if enable_labeller {
            MaglevCompilationInfo::set_graph_labeller(
                compilation_info,
                rt::new_at(
                    rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                    MaglevGraphLabeller::new(),
                ),
            );
            optional_MaglevGraphLabellerScope::emplace_MaglevGraphLabeller_ptr_0(
                &raw mut graph_labeller_scope,
                &mut MaglevCompilationInfo::graph_labeller(compilation_info),
            );
        }
        if MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
        {
            rt::large!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(
                tracing_scope,
                Isolate::GetCodeTracer(LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate)),
            );
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        MaglevCompilationInfo::function_name(compilation_info),
                    ),
                    c" using Maglev".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        if MaglevCompilationInfo::trace_json_enabled(compilation_info) {
            let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(&raw mut unparked_scope, local_isolate, true);
            let _unparked_scope = rt::guard(&raw mut unparked_scope);
            let isolate = LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate);
            let shared_info = SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
            ));
            let script = direct_handle_Script_Tagged_Script_LocalIsolate_ptr_145(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared_info.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                local_isolate,
            );
            // TODO(dmercadier): this is opening JSON structures, but if we bail out
            // during compilation, we might never close them. We should use a RAII
            // structure with a desctructor to make sure that the JSON structures are
            // always closed at the end. (Turbolizer can handle some invalid JSON, but
            // it would be better not to rely on that)
            rt::large!(json_of, MaglevJsonFile);
            MaglevJsonFile::ctor(json_of, compilation_info, ios_base::trunc);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\" : ".as_ptr());
            JsonPrintFunctionSource(
                json_of as *mut ostream,
                -1,
                MaglevCompilationInfo::function_name(compilation_info),
                script,
                isolate,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared_info),
                false,
            );
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n\"phases\":[\n".as_ptr());
        }
        {
            let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(&raw mut unparked_scope, local_isolate, true);
            let _unparked_scope_2 = rt::guard(&raw mut unparked_scope);
            if (*v8_flags.p()).maglev_print_bytecode.to_bool()
                && MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            {
                let top_level_unit = MaglevCompilationInfo::toplevel_compilation_unit(compilation_info);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Compiling ".as_ptr()),
                        &Brief::new_1(MaglevCompilationInfo::toplevel_function(compilation_info).op_deref().base.base),
                    ),
                    c" with Maglev".as_ptr(),
                );
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n----- Bytecode array -----".as_ptr()),
                    Some(endl_i8_char_traits_i8),
                );
                BytecodeArray::Disassemble_Handle_BytecodeArray(
                    BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(top_level_unit)),
                    cout.p(),
                );
                if (*v8_flags.p()).maglev_print_feedback.to_bool() {
                    Print_1_usize_ostream_ref(
                        FeedbackVectorRef::object(&MaglevCompilationUnit::feedback(top_level_unit))
                            .op_deref()
                            .base
                            .base,
                        cout.p(),
                    );
                }
            }
            {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevGraphBuilding".as_ptr(), __size_: 19 },
                );
                rt::large!(graph_builder, MaglevGraphBuilder);
                MaglevGraphBuilder::ctor(
                    graph_builder,
                    local_isolate,
                    MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
                    graph,
                    std::ptr::null_mut::<MaglevCallerDetails>(),
                );
                let _graph_builder = rt::guard(graph_builder);
                if !MaglevGraphBuilder::Build(graph_builder) {
                    return false;
                }
                PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kMaglevGraphBuilding);
            }
            if (*v8_flags.p()).maglev_non_eager_inlining.to_bool() {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevInlining".as_ptr(), __size_: 14 },
                );
                let mut inliner = rt::room!(MaglevInliner);
                MaglevInliner::ctor(&raw mut inliner, graph);
                let _inliner = rt::guard(&raw mut inliner);
                if !MaglevInliner::Run(&raw mut inliner) {
                    return false;
                }
                PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kInlining);
            }
            if (*v8_flags.p()).maglev_truncation.to_bool() && Graph::may_have_truncation(graph) {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevTruncation".as_ptr(), __size_: 16 },
                );
                let mut propagate = rt::room!(GraphBackwardProcessor_PropagateTruncationProcessor);
                GraphBackwardProcessor_PropagateTruncationProcessor::ctor_Graph_ptr_ref(&raw mut propagate, graph);
                let _propagate = rt::guard(&raw mut propagate);
                GraphBackwardProcessor_PropagateTruncationProcessor::ProcessGraph(&raw mut propagate, graph);
                PrintGraph(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kTruncationPropagation);
                rt::large!(truncate, GraphProcessor_TruncationProcessor);
                GraphProcessor_TruncationProcessor::ctor_Graph_ptr_ref(truncate, graph);
                let _truncate = rt::guard(truncate);
                GraphProcessor_TruncationProcessor::ProcessGraph(truncate, graph);
                PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kTruncation);
            }
            if (*v8_flags.p()).maglev_untagged_phis.to_bool() {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevPhiUntagging".as_ptr(), __size_: 18 },
                );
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
                PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kPhiUntagging);
            }
        }
        {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"MaglevDeadCodeMarking".as_ptr(), __size_: 21 },
            );
            if Graph::may_have_unreachable_blocks(graph) {
                Graph::RemoveUnreachableBlocks(graph);
            }
            Graph::UnwrapDeoptFrames(graph);
            rt::large!(processor, GraphProcessor_39ed);
            GraphProcessor_39ed::ctor(processor);
            let _processor = rt::guard(processor);
            GraphProcessor_39ed::ProcessGraph(processor, graph);
            PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kAnyUseMarking);
        }
        {
            let mut regalloc_info = RegallocBlockInfo::new();
            let _regalloc_info = rt::guard(&raw mut regalloc_info);
            {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevNodeProcessing".as_ptr(), __size_: 20 },
                );
                let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(&raw mut unparked_scope, local_isolate, true);
                let _unparked_scope_3 = rt::guard(&raw mut unparked_scope);
                let mut processor = GraphProcessor_8e9d::new_LiveRangeAndNextUseProcessor(
                    &mut rt::scoped(LiveRangeAndNextUseProcessor::new_MaglevCompilationInfo_ptr(
                        compilation_info,
                        graph,
                        &raw mut regalloc_info,
                    ))
                    .0,
                );
                let _processor_2 = rt::guard(&raw mut processor);
                GraphProcessor_8e9d::ProcessGraph(&raw mut processor, graph);
                PrintAndVerify(graph, (*v8_flags.p()).print_maglev_graphs.to_bool(), kDeadNodeSweeping);
            }
            {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaglevRegisterAllocation".as_ptr(), __size_: 24 },
                );
                rt::large!(allocator, StraightForwardRegisterAllocator);
                StraightForwardRegisterAllocator::ctor(allocator, compilation_info, graph, &raw mut regalloc_info);
                let _allocator = rt::guard(allocator);
                PrintGraph(graph, (*v8_flags.p()).print_maglev_graph.to_bool(), kRegAlloc);
            }
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // FunctionEntryStackCheck runs. A frame no larger than the smallest OS page
        // cannot step over a guard page, so bail out rather than emit an unchecked
        // stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Turboshaft as well.
        if Graph::tagged_stack_slots(graph).wrapping_add(Graph::untagged_stack_slots(graph)) > kMaxStackSlots {
            return false;
        }
        {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"MaglevCodeAssembly".as_ptr(), __size_: 18 },
            );
            let mut unparked_scope = rt::room!(UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(&raw mut unparked_scope, local_isolate, true);
            let _unparked_scope_4 = rt::guard(&raw mut unparked_scope);
            let mut code_generator = make_unique_4773(local_isolate, compilation_info, graph);
            let _code_generator = rt::guard(&raw mut code_generator);
            let success = MaglevCodeGenerator::Assemble(code_generator.op_arrow());
            if (*v8_flags.p()).maglev_build_code_on_background.to_bool() || !success {
                JSHeapBroker::DetachCanonicalHandles_MaglevCompilationInfo(
                    MaglevCompilationInfo::broker(compilation_info),
                    compilation_info,
                );
            }
            if !success {
                return false;
            }
            // Stash the compiled code_generator on the compilation info.
            MaglevCompilationInfo::set_code_generator(
                compilation_info,
                unique_ptr_MaglevCodeGenerator::new(&raw mut code_generator),
            );
        }
        true
    }

    // static
    pub unsafe fn GenerateCode(
        isolate: *mut Isolate,
        compilation_info: *mut MaglevCompilationInfo,
    ) -> pair_MaybeHandle_Code_BailoutReason {
        let code_generator = MaglevCompilationInfo::code_generator(compilation_info);
        let mut code = Handle_Code::new();
        {
            let mut current_thread_graph_labeller = optional_MaglevGraphLabellerScope::new();
            let _current_thread_graph_labeller = rt::guard(&raw mut current_thread_graph_labeller);
            if MaglevCompilationInfo::has_graph_labeller(compilation_info) {
                optional_MaglevGraphLabellerScope::emplace_MaglevGraphLabeller_ptr_0(
                    &raw mut current_thread_graph_labeller,
                    &mut MaglevCompilationInfo::graph_labeller(compilation_info),
                );
            }
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"MaglevCodeGeneration".as_ptr(), __size_: 20 },
            );
            if MaglevCompilationInfo::is_detached(compilation_info)
                || !MaglevCodeGenerator::Generate(code_generator, isolate).ToHandle_Code(&raw mut code)
            {
                SharedFunctionInfo::set_maglev_compilation_failed(
                    SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                        MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
                    ))
                    .op_arrow()
                    .op_arrow(),
                    true,
                );
                return pair_MaybeHandle_Code_BailoutReason::new_a63f(
                    MaybeHandle_Code::new(),
                    bailout_reason::kMaglevCodeGenerationFailed,
                );
            }
        }
        if MaglevCompilationInfo::trace_json_enabled(compilation_info) {
            FinalizeMaglevLogging(isolate, compilation_info, MaglevCodeGenerator::graph(code_generator), code);
        }
        if MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
        {
            rt::large!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, Isolate::GetCodeTracer(isolate));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Finished compiling method ".as_ptr(),
                        ),
                        MaglevCompilationInfo::function_name(compilation_info),
                    ),
                    c" using Maglev".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"MaglevCommittingDependencies".as_ptr(), __size_: 28 },
        );
        if !CompilationDependencies::Commit(
            JSHeapBroker::dependencies(MaglevCompilationInfo::broker(compilation_info)),
            code,
        ) {
            JSFunction::SetTieringInProgress(
                MaglevCompilationInfo::toplevel_function(compilation_info).op_arrow().op_arrow(),
                isolate,
                false,
                BytecodeOffset::None_(),
            );
            // Don't `set_maglev_compilation_failed` s.t. we may reattempt
            // compilation.
            // TODO(v8:7700): Make this more robust, i.e.: don't recompile endlessly.
            JSFunction::SetInterruptBudget(
                MaglevCompilationInfo::toplevel_function(compilation_info).op_arrow().op_arrow(),
                isolate,
                budget_modification::kReduce,
                optional_CodeKind::new(),
            );
            return pair_MaybeHandle_Code_BailoutReason::new_a63f(
                MaybeHandle_Code::new(),
                bailout_reason::kBailedOutDueToDependencyChange,
            );
        }
        if (*v8_flags.p()).print_maglev_code.to_bool() {
            Print_1_usize(code.op_deref().base.base);
        }
        pair_MaybeHandle_Code_BailoutReason::new_Handle_Code_ref_BailoutReason_0(code, bailout_reason::kNoReason)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompiler {
    pub _empty: u8,
}
