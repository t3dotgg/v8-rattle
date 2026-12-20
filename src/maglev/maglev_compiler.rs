// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compiler.cc, src/maglev/maglev-compiler.h

use crate::imports::cout;
use crate::include::v8_internal::KB;
use crate::lib::ios::ios_base;
use crate::lib::memory::UniquePtrMaglevCodeGenerator;
use crate::lib::optional::{OptionalMoveBaseMaglevGraphLabellerScope, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairCodeMaybeHandle;
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::common::globals::{HeapObjectReferenceType, SYSTEM_POINTER_SIZE};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, FeedbackVectorRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::copies::lib::memory::make_unique_maglev_code_generator;
use crate::src::copies::lib::ostream::endl;
use crate::src::diagnostics::code_tracer::StreamScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged_local_isolate};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_graph_printer;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor, GraphProcessor, GraphProcessorReachableExceptionHandlerTracker,
    NodeMultiProcessorDeadNodeSweepingProcessor, NodeMultiProcessorReturnedValueRepresentationSelector,
};
use crate::src::maglev::maglev_graph_serializer::{
    MaglevJsonFile, finalize_maglev_logging, json_print_function_source, print_maglev_graph_as_json,
};
use crate::src::maglev::maglev_inlining::MaglevInliner;
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor;
use crate::src::maglev::maglev_regalloc::{RegallocBlockInfo, StraightForwardRegisterAllocator};
use crate::src::maglev::maglev_truncation::{PropagateTruncationProcessor, TruncationProcessor};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::tagged_impl::{print, print_with_os};
use crate::src::utils::utils::BytecodeOffset;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompiler {
    pub _empty: u8,
}

pub const MAX_STACK_SLOTS: u32 = (4 * KB / SYSTEM_POINTER_SIZE) as u32;

pub unsafe fn print_graph(graph: *mut Graph, condition: bool, phase: MaglevPhase) {
    let info = Graph::compilation_info(graph);
    if condition && MaglevCompilationInfo::is_tracing_enabled(info) {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(
                JSHeapBroker::local_isolate(Graph::broker(graph)),
                true
            )
        );
        basic_ostream::shl(
            print_str(print_str(print_str(cout.p(), c"\n----- ".as_ptr()), phase_name(phase)), c" -----".as_ptr()),
            Some(endl),
        );
        maglev_graph_printer::print_graph(cout.p(), graph, phase);
    }
    if MaglevCompilationInfo::trace_json_enabled(info) {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(
                JSHeapBroker::local_isolate(Graph::broker(graph)),
                true
            )
        );
        print_maglev_graph_as_json(info, graph, phase);
    }
}

pub unsafe fn print_and_verify(graph: *mut Graph, printing_condition: bool, phase: MaglevPhase) {
    print_graph(graph, printing_condition, phase);
}

impl MaglevCompiler {
    pub unsafe fn compile(local_isolate: *mut LocalIsolate, compilation_info: *mut MaglevCompilationInfo) -> bool {
        MaglevCompilationInfo::set_optimization_id(compilation_info, LocalIsolate::next_optimization_id(local_isolate));
        rt::scoped!(optional_2<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>, graph_labeller_scope = optional_2::<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>::new());
        let graph = Graph::make(compilation_info);
        let enable_labeller = MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
            || MaglevCompilationInfo::collect_source_positions(compilation_info)
            || FlagValues::CODE_COMMENTS.to_bool();
        if enable_labeller {
            MaglevCompilationInfo::set_graph_labeller(
                compilation_info,
                rt::new_at(
                    rt::operator_new(size_of::<MaglevGraphLabeller>()) as *mut MaglevGraphLabeller,
                    MaglevGraphLabeller::new(),
                ),
            );
            optional_2::<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>::emplace_maglev_graph_labeller(&raw mut graph_labeller_scope, &mut MaglevCompilationInfo::graph_labeller(compilation_info));
        }
        if MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
        {
            rt::object!(
                tracing_scope = StreamScope::construct(Isolate::get_code_tracer(
                    LocalIsolate::get_main_thread_isolate_unsafe(local_isolate)
                ))
            );
            basic_ostream::shl(
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        MaglevCompilationInfo::function_name(compilation_info),
                    ),
                    c" using Maglev".as_ptr(),
                ),
                Some(endl),
            );
        }
        if MaglevCompilationInfo::trace_json_enabled(compilation_info) {
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            let isolate = LocalIsolate::get_main_thread_isolate_unsafe(local_isolate);
            let shared_info = SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
            ));
            let script = direct_handle_tagged_local_isolate::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_info.arrow().arrow(),
                )),
                local_isolate,
            );
            // TODO(dmercadier): this is opening JSON structures, but if we bail out
            // during compilation, we might never close them. We should use a RAII
            // structure with a desctructor to make sure that the JSON structures are
            // always closed at the end. (Turbolizer can handle some invalid JSON, but
            // it would be better not to rely on that)
            rt::object!(json_of = MaglevJsonFile::construct(compilation_info, ios_base::TRUNC));
            print_str(json_of as *mut basic_ostream, c"{\"function\" : ".as_ptr());
            json_print_function_source(
                json_of as *mut basic_ostream,
                -1,
                MaglevCompilationInfo::function_name(compilation_info),
                script,
                isolate,
                DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
                false,
            );
            print_str(json_of as *mut basic_ostream, c",\n\"phases\":[\n".as_ptr());
        }
        {
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            if (*V8_FLAGS.p()).maglev_print_bytecode.to_bool()
                && MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            {
                let top_level_unit = MaglevCompilationInfo::toplevel_compilation_unit(compilation_info);
                print_str(
                    print_brief(
                        print_str(cout.p(), c"Compiling ".as_ptr()),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            MaglevCompilationInfo::toplevel_function(compilation_info).deref().base.base,
                        ),
                    ),
                    c" with Maglev".as_ptr(),
                );
                basic_ostream::shl(print_str(cout.p(), c"\n----- Bytecode array -----".as_ptr()), Some(endl));
                BytecodeArray::disassemble_bytecode_array(
                    BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(top_level_unit)),
                    cout.p(),
                );
                if (*V8_FLAGS.p()).maglev_print_feedback.to_bool() {
                    print_with_os(
                        FeedbackVectorRef::object(&MaglevCompilationUnit::feedback(top_level_unit)).deref().base.base,
                        cout.p(),
                    );
                }
            }
            {
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevGraphBuilding".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData
                });
                rt::object!(
                    graph_builder = MaglevGraphBuilder::construct(
                        local_isolate,
                        MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
                        graph,
                        std::ptr::null_mut::<MaglevCallerDetails>()
                    )
                );
                if !MaglevGraphBuilder::build(graph_builder) {
                    return false;
                }
                print_and_verify(
                    graph,
                    (*V8_FLAGS.p()).print_maglev_graphs.to_bool(),
                    MaglevPhase::MaglevGraphBuilding,
                );
            }
            if (*V8_FLAGS.p()).maglev_non_eager_inlining.to_bool() {
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevInlining".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData
                });
                rt::object!(inliner = MaglevInliner::construct(graph));
                if !MaglevInliner::run(inliner) {
                    return false;
                }
                print_and_verify(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::Inlining);
            }
            if (*V8_FLAGS.p()).maglev_truncation.to_bool() && Graph::may_have_truncation(graph) {
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevTruncation".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData
                });
                rt::object!(propagate = GraphBackwardProcessor::<PropagateTruncationProcessor>::construct(graph));
                GraphBackwardProcessor::<PropagateTruncationProcessor>::process_graph(propagate, graph);
                print_graph(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::TruncationPropagation);
                rt::object!(
                    GraphProcessor<TruncationProcessor>,
                    truncate = GraphProcessor::<TruncationProcessor>::construct::<Graph>(graph)
                );
                GraphProcessor::<TruncationProcessor>::process_graph_truncation_processor(truncate, graph);
                print_and_verify(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::Truncation);
            }
            if (*V8_FLAGS.p()).maglev_untagged_phis.to_bool() {
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevPhiUntagging".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData
                });
                rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
                rt::object!(representation_selector = MaglevPhiRepresentationSelector::construct(graph));
                let mut processor =
                    GraphProcessorReachableExceptionHandlerTracker::new_maglev_phi_representation_selector(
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
                print_and_verify(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::PhiUntagging);
            }
        }
        {
            // Post-hoc optimisation:
            //   - Remove unreachable blocks
            //   - Dead node marking
            //   - Cleaning up identity nodes
            synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                __data: c"MaglevDeadCodeMarking".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData
            });
            if Graph::may_have_unreachable_blocks(graph) {
                Graph::remove_unreachable_blocks(graph);
            }
            Graph::unwrap_deopt_frames(graph);
            rt::object!(processor = GraphProcessor::<NodeMultiProcessorReturnedValueRepresentationSelector>::construct_returned_value_representation_selector());
            GraphProcessor::<NodeMultiProcessorReturnedValueRepresentationSelector>::process_graph_returned_value_representation_selector(processor, graph);
            print_and_verify(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::AnyUseMarking);
        }
        {
            rt::scoped!(RegallocBlockInfo, regalloc_info = RegallocBlockInfo::new());
            {
                // Preprocessing for register allocation and code gen:
                //   - Remove dead nodes
                //   - Collect input/output location constraints
                //   - Find the maximum number of stack arguments passed to calls
                //   - Collect use information, for SSA liveness and next-use distance.
                //   - Mark
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevNodeProcessing".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData
                });
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                rt::scoped!(GraphProcessor<NodeMultiProcessorDeadNodeSweepingProcessor>, processor = GraphProcessor::<NodeMultiProcessorDeadNodeSweepingProcessor>::from_dead_node_sweeping_processor(&mut rt::scoped(LiveRangeAndNextUseProcessor::new(compilation_info, graph, &raw mut regalloc_info)).0));
                GraphProcessor::<NodeMultiProcessorDeadNodeSweepingProcessor>::process_graph_dead_node_sweeping_processor_node_multi_processor(&raw mut processor, graph);
                print_and_verify(graph, (*V8_FLAGS.p()).print_maglev_graphs.to_bool(), MaglevPhase::DeadNodeSweeping);
            }
            {
                synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaglevRegisterAllocation".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData
                });
                rt::object!(
                    allocator =
                        StraightForwardRegisterAllocator::construct(compilation_info, graph, &raw mut regalloc_info)
                );
                print_graph(graph, (*V8_FLAGS.p()).print_maglev_graph.to_bool(), MaglevPhase::RegAlloc);
            }
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // FunctionEntryStackCheck runs. A frame no larger than the smallest OS page
        // cannot step over a guard page, so bail out rather than emit an unchecked
        // stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Turboshaft as well.
        if Graph::tagged_stack_slots(graph).wrapping_add(Graph::untagged_stack_slots(graph)) > MAX_STACK_SLOTS {
            return false;
        }
        {
            synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                __data: c"MaglevCodeAssembly".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData
            });
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            rt::scoped!(
                UniquePtrMaglevCodeGenerator,
                code_generator = make_unique_maglev_code_generator(local_isolate, compilation_info, graph)
            );
            let success = MaglevCodeGenerator::assemble(code_generator.arrow());
            if (*V8_FLAGS.p()).maglev_build_code_on_background.to_bool() || !success {
                JSHeapBroker::detach_canonical_handles::<MaglevCompilationInfo>(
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
                UniquePtrMaglevCodeGenerator::new_move(&raw mut code_generator),
            );
        }
        true
    }

    /// Called on the main thread after Compile has completed.
    /// TODO(v8:7700): Move this to a different class?
    pub unsafe fn generate_code(
        isolate: *mut Isolate,
        compilation_info: *mut MaglevCompilationInfo,
    ) -> PairCodeMaybeHandle {
        let code_generator = MaglevCompilationInfo::code_generator(compilation_info);
        let mut code = Handle::<Code>::new();
        {
            rt::scoped!(optional_2<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>, current_thread_graph_labeller = optional_2::<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>::new());
            if MaglevCompilationInfo::has_graph_labeller(compilation_info) {
                optional_2::<MaglevGraphLabellerScope, OptionalMoveBaseMaglevGraphLabellerScope>::emplace_maglev_graph_labeller(&raw mut current_thread_graph_labeller, &mut MaglevCompilationInfo::graph_labeller(compilation_info));
            }
            synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
                __data: c"MaglevCodeGeneration".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData
            });
            if MaglevCompilationInfo::is_detached(compilation_info)
                || !MaglevCodeGenerator::generate(code_generator, isolate).to_handle(&raw mut code)
            {
                SharedFunctionInfo::set_maglev_compilation_failed(
                    SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
                        MaglevCompilationInfo::toplevel_compilation_unit(compilation_info),
                    ))
                    .arrow()
                    .arrow(),
                    true,
                );
                return PairCodeMaybeHandle::with_t1(
                    MaybeHandle::<Code>::new(),
                    BailoutReason::MaglevCodeGenerationFailed,
                );
            }
        }
        if MaglevCompilationInfo::trace_json_enabled(compilation_info) {
            finalize_maglev_logging(isolate, compilation_info, MaglevCodeGenerator::graph(code_generator), code);
        }
        if MaglevCompilationInfo::is_tracing_enabled(compilation_info)
            || MaglevCompilationInfo::trace_json_enabled(compilation_info)
        {
            rt::object!(tracing_scope = StreamScope::construct(Isolate::get_code_tracer(isolate)));
            basic_ostream::shl(
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Finished compiling method ".as_ptr(),
                        ),
                        MaglevCompilationInfo::function_name(compilation_info),
                    ),
                    c" using Maglev".as_ptr(),
                ),
                Some(endl),
            );
        }
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MaglevCommittingDependencies".as_ptr(),
                __size: 28,
                _of: std::marker::PhantomData,
            },
        );
        if !CompilationDependencies::commit(
            JSHeapBroker::dependencies(MaglevCompilationInfo::broker(compilation_info)),
            code,
        ) {
            JSFunction::set_tiering_in_progress(
                MaglevCompilationInfo::toplevel_function(compilation_info).arrow().arrow(),
                isolate,
                false,
                BytecodeOffset::none(),
            );
            // Don't `set_maglev_compilation_failed` s.t. we may reattempt
            // compilation.
            // TODO(v8:7700): Make this more robust, i.e.: don't recompile endlessly.
            JSFunction::set_interrupt_budget(
                MaglevCompilationInfo::toplevel_function(compilation_info).arrow().arrow(),
                isolate,
                BudgetModification::Reduce,
                optional::<CodeKind>::new_code_kind(),
            );
            return PairCodeMaybeHandle::with_t1(
                MaybeHandle::<Code>::new(),
                BailoutReason::BailedOutDueToDependencyChange,
            );
        }
        if (*V8_FLAGS.p()).print_maglev_code.to_bool() {
            print(code.deref().base.base);
        }
        PairCodeMaybeHandle::with_u1_move_4::<Handle<Code>, Code>(code, BailoutReason::NoReason)
    }
}
