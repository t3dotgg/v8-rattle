// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compiler.cc, src/maglev/maglev-compiler.h

use crate::imports::cout;
use crate::include::v8_internal::KB;
use crate::lib::ios::ios_base;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{OptionalMaglevGraphLabellerScope, optional_2};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::js_heap_broker::UnparkedScopeIfNeeded;
use crate::src::copies::lib::memory::make_unique_maglev_code_generator;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::code_tracer::StreamScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged_local_isolate};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_graph_printer;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_processor::{
    GraphBackwardProcessor, GraphProcessor, NodeMultiProcessor, NodeMultiProcessor3,
    NodeMultiProcessorDeadNodeSweepingProcessor,
};
use crate::src::maglev::maglev_graph_serializer::{
    MaglevJsonFile, finalize_maglev_logging, json_print_function_source, print_maglev_graph_as_json,
};
use crate::src::maglev::maglev_inlining::{MaglevInliner, ReturnedValueRepresentationSelector};
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    AnyUseMarkingProcessor, ReachableExceptionHandlerTracker,
};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{
    LiveRangeAndNextUseProcessor, RegallocNodeInfoAllocationProcessor,
};
use crate::src::maglev::maglev_regalloc::{RegallocBlockInfo, StraightForwardRegisterAllocator};
use crate::src::maglev::maglev_truncation::{PropagateTruncationProcessor, TruncationProcessor};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::BudgetModification;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::{print, print_with_os};
use crate::src::utils::utils::BytecodeOffset;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompiler {
    pub _empty: u8,
}

pub const MAX_STACK_SLOTS: u32 = (4 * KB / SYSTEM_POINTER_SIZE) as u32;

pub unsafe fn print_graph(graph: Ptr<Graph>, condition: bool, phase: MaglevPhase) {
    let info = graph.compilation_info();
    if condition && info.is_tracing_enabled() {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(graph.broker().local_isolate(), true)
        );
        print_str(print_str(print_str(cout.p(), c"\n----- ".p()), phase_name(phase)), c" -----".p())
            .shl(Some(endl_plain));
        maglev_graph_printer::print_graph(cout.p(), graph, phase);
    }
    if info.trace_json_enabled() {
        rt::object!(
            unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(graph.broker().local_isolate(), true)
        );
        print_maglev_graph_as_json(info, graph, phase);
    }
}

pub unsafe fn print_and_verify(graph: Ptr<Graph>, printing_condition: bool, phase: MaglevPhase) {
    print_graph(graph, printing_condition, phase);
}

impl MaglevCompiler {
    pub unsafe fn compile(local_isolate: Ptr<LocalIsolate>, compilation_info: Ptr<MaglevCompilationInfo>) -> bool {
        compilation_info.set_optimization_id(local_isolate.next_optimization_id());
        rt::scoped!(OptionalMaglevGraphLabellerScope, graph_labeller_scope = OptionalMaglevGraphLabellerScope::new());
        let graph = Graph::make(compilation_info);
        let enable_labeller = compilation_info.is_tracing_enabled()
            || compilation_info.trace_json_enabled()
            || compilation_info.collect_source_positions()
            || FlagValues::CODE_COMMENTS.to_value();
        if enable_labeller {
            compilation_info.set_graph_labeller(rt::new_at(
                rt::operator_new(size_of::<MaglevGraphLabeller>()).cast::<MaglevGraphLabeller>(),
                MaglevGraphLabeller::new(),
            ));
            graph_labeller_scope.emplace_with_arg_2::<Ptr<MaglevGraphLabeller>, Ptr<MaglevGraphLabeller>>(Ptr::to(
                &mut compilation_info.graph_labeller(),
            ));
        }
        if compilation_info.is_tracing_enabled() || compilation_info.trace_json_enabled() {
            rt::object!(
                tracing_scope =
                    StreamScope::construct(local_isolate.get_main_thread_isolate_unsafe().get_code_tracer())
            );
            print_str(
                print_string(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Begin compiling method ".p(),
                    ),
                    compilation_info.function_name(),
                ),
                c" using Maglev".p(),
            )
            .shl(Some(endl_plain));
        }
        if compilation_info.trace_json_enabled() {
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            let isolate = local_isolate.get_main_thread_isolate_unsafe();
            let shared_info = compilation_info.toplevel_compilation_unit().shared_function_info().object();
            let script = direct_handle_tagged_local_isolate::<Script, _, Handle_2<Script>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
                local_isolate,
            );
            // TODO(dmercadier): this is opening JSON structures, but if we bail out
            // during compilation, we might never close them. We should use a RAII
            // structure with a desctructor to make sure that the JSON structures are
            // always closed at the end. (Turbolizer can handle some invalid JSON, but
            // it would be better not to rely on that)
            rt::object!(json_of = MaglevJsonFile::construct(compilation_info, ios_base::TRUNC));
            print_str(json_of.cast(), c"{\"function\" : ".p());
            json_print_function_source(
                json_of.cast(),
                -1,
                compilation_info.function_name(),
                script,
                isolate,
                DirectHandle::from_handle(shared_info),
                false,
            );
            print_str(json_of.cast(), c",\n\"phases\":[\n".p());
        }
        {
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            if V8_FLAGS.maglev_print_bytecode.to_value() && compilation_info.is_tracing_enabled() {
                let top_level_unit = compilation_info.toplevel_compilation_unit();
                print_str(
                    print_brief(
                        print_str(cout.p(), c"Compiling ".p()),
                        Ptr::to(&mut Brief::new(compilation_info.toplevel_function().deref().base.base)),
                    ),
                    c" with Maglev".p(),
                );
                print_str(cout.p(), c"\n----- Bytecode array -----".p()).shl(Some(endl_plain));
                BytecodeArray::disassemble_bytecode_array(top_level_unit.bytecode().object(), cout.p());
                if V8_FLAGS.maglev_print_feedback.to_value() {
                    print_with_os(top_level_unit.feedback().object().deref().base.base, cout.p());
                }
            }
            {
                synchronization_point!(string_view::of(c"MaglevGraphBuilding"));
                rt::object!(
                    graph_builder = MaglevGraphBuilder::construct(
                        local_isolate,
                        compilation_info.toplevel_compilation_unit(),
                        graph,
                        Ptr::null()
                    )
                );
                if !graph_builder.build() {
                    return false;
                }
                print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::MaglevGraphBuilding);
            }
            if V8_FLAGS.maglev_non_eager_inlining.to_value() {
                synchronization_point!(string_view::of(c"MaglevInlining"));
                let inliner = MaglevInliner::new(graph);
                if !inliner.run() {
                    return false;
                }
                print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::Inlining);
            }
            if V8_FLAGS.maglev_truncation.to_value() && graph.may_have_truncation() {
                synchronization_point!(string_view::of(c"MaglevTruncation"));
                rt::object!(propagate = GraphBackwardProcessor::<PropagateTruncationProcessor>::construct(graph));
                propagate.process_graph(graph);
                print_graph(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::TruncationPropagation);
                rt::object!(truncate = GraphProcessor::<TruncationProcessor>::construct(graph));
                truncate.process_graph(graph);
                print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::Truncation);
            }
            if V8_FLAGS.maglev_untagged_phis.to_value() {
                synchronization_point!(string_view::of(c"MaglevPhiUntagging"));
                rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
                rt::object!(representation_selector = MaglevPhiRepresentationSelector::construct(graph));
                let processor =
                    GraphProcessor::<
                        NodeMultiProcessor<Ptr<ReachableExceptionHandlerTracker>, Ptr<MaglevPhiRepresentationSelector>>,
                    >::new_maglev_phi_representation_selector(tracker, representation_selector);
                processor.process_graph(graph);
                if graph.may_have_unreachable_blocks() {
                    graph.remove_unreachable_blocks();
                }
                print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::PhiUntagging);
            }
        }
        {
            // Post-hoc optimisation:
            //   - Remove unreachable blocks
            //   - Dead node marking
            //   - Cleaning up identity nodes
            synchronization_point!(string_view::of(c"MaglevDeadCodeMarking"));
            if graph.may_have_unreachable_blocks() {
                graph.remove_unreachable_blocks();
            }
            graph.unwrap_deopt_frames();
            rt::object!(
                processor = GraphProcessor::<
                    NodeMultiProcessor3<
                        ReturnedValueRepresentationSelector,
                        AnyUseMarkingProcessor,
                        RegallocNodeInfoAllocationProcessor,
                    >,
                >::construct()
            );
            processor.process_graph(graph);
            print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::AnyUseMarking);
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
                synchronization_point!(string_view::of(c"MaglevNodeProcessing"));
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                rt::local!(processor, GraphProcessor<NodeMultiProcessorDeadNodeSweepingProcessor>);
                {
                    rt::temp!(t, LiveRangeAndNextUseProcessor);
                    processor.construct({
                        t.p().construct(compilation_info, graph, regalloc_info.p());
                        t.live()
                    });
                }
                let _processor = rt::guard(processor);
                processor.process_graph(graph);
                print_and_verify(graph, V8_FLAGS.print_maglev_graphs.to_value(), MaglevPhase::DeadNodeSweeping);
            }
            synchronization_point!(string_view::of(c"MaglevRegisterAllocation"));
            rt::object!(
                allocator = StraightForwardRegisterAllocator::construct(compilation_info, graph, regalloc_info.p())
            );
            print_graph(graph, V8_FLAGS.print_maglev_graph.to_value(), MaglevPhase::RegAlloc);
        }
        // The prologue grows the frame with a single stack pointer decrement, before
        // FunctionEntryStackCheck runs. A frame no larger than the smallest OS page
        // cannot step over a guard page, so bail out rather than emit an unchecked
        // stack pointer jump of arbitrary size.
        // When replacing this bailout with a different strategy, consider doing the
        // same in Turboshaft as well.
        if graph.tagged_stack_slots().wrapping_add(graph.untagged_stack_slots()) > MAX_STACK_SLOTS {
            return false;
        }
        {
            synchronization_point!(string_view::of(c"MaglevCodeAssembly"));
            rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
            rt::scoped!(unique_ptr<MaglevCodeGenerator, default_delete<MaglevCodeGenerator>>, code_generator = make_unique_maglev_code_generator(local_isolate, compilation_info, graph));
            let success = code_generator.assemble();
            if V8_FLAGS.maglev_build_code_on_background.to_value() || !success {
                compilation_info.broker().detach_canonical_handles_maglev_compilation_info(compilation_info);
            }
            if !success {
                return false;
            }
            compilation_info.broker().dependencies().prepare_for_commit();
            // Stash the compiled code_generator on the compilation info.
            compilation_info.set_code_generator(unique_ptr::new_move(code_generator.p()));
        }
        true
    }

    /// Called on the main thread after Compile has completed.
    /// TODO(v8:7700): Move this to a different class?
    pub unsafe fn generate_code(
        isolate: Ptr<Isolate>,
        compilation_info: Ptr<MaglevCompilationInfo>,
    ) -> pair<MaybeHandle<Code>, BailoutReason> {
        let code_generator = compilation_info.code_generator();
        rt::dcheck!(!code_generator.is_null());
        let mut code = Handle_2::<Code>::new();
        {
            rt::scoped!(
                OptionalMaglevGraphLabellerScope,
                current_thread_graph_labeller = OptionalMaglevGraphLabellerScope::new()
            );
            if compilation_info.has_graph_labeller() {
                current_thread_graph_labeller.emplace_with_arg_2::<Ptr<MaglevGraphLabeller>, Ptr<MaglevGraphLabeller>>(
                    Ptr::to(&mut compilation_info.graph_labeller()),
                );
            }
            synchronization_point!(string_view::of(c"MaglevCodeGeneration"));
            if compilation_info.is_detached() || !code_generator.generate(isolate).to_handle(code.p()) {
                compilation_info
                    .toplevel_compilation_unit()
                    .shared_function_info()
                    .object()
                    .set_maglev_compilation_failed(true);
                return pair::with_t1(MaybeHandle::<Code>::new(), BailoutReason::MaglevCodeGenerationFailed);
            }
        }
        if compilation_info.trace_json_enabled() {
            finalize_maglev_logging(isolate, compilation_info, code_generator.graph(), code);
        }
        if compilation_info.is_tracing_enabled() || compilation_info.trace_json_enabled() {
            rt::object!(tracing_scope = StreamScope::construct(isolate.get_code_tracer()));
            print_str(
                print_string(
                    print_str(
                        print_str(tracing_scope.stream(), c"---------------------------------------------------\n".p()),
                        c"Finished compiling method ".p(),
                    ),
                    compilation_info.function_name(),
                ),
                c" using Maglev".p(),
            )
            .shl(Some(endl_plain));
        }
        synchronization_point!(string_view::of(c"MaglevCommittingDependencies"));
        if !compilation_info.broker().dependencies().commit(code) {
            compilation_info.toplevel_function().set_tiering_in_progress(isolate, false, BytecodeOffset::none());
            // Don't `set_maglev_compilation_failed` s.t. we may reattempt
            // compilation.
            // TODO(v8:7700): Make this more robust, i.e.: don't recompile endlessly.
            compilation_info.toplevel_function().set_interrupt_budget(
                isolate,
                BudgetModification::Reduce,
                optional_2::new(),
            );
            return pair::with_t1(MaybeHandle::<Code>::new(), BailoutReason::BailedOutDueToDependencyChange);
        }
        if V8_FLAGS.print_maglev_code.to_value() {
            print(code.deref().base.base);
        }
        pair::with_u1_move::<_, Code>(code, BailoutReason::NoReason)
    }
}
