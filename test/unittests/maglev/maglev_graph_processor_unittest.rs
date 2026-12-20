// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-processor-unittest.cc

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMaglevCompilationInfo, UniquePtrMaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest,
    UniquePtrMaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest,
    UniquePtrMaglevGraphProcessorTestSubgraphAbruptExitTest,
    UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest,
    UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest,
    UniquePtrMaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest, UniquePtrPersistentHandles,
    allocator, make_unique, unique_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphBackwardProcessorFirstBackwardProcessor, ProcessResult,
};
use crate::src::maglev::maglev_inlining::{PostProcessBasicBlock, PreProcessBasicBlock};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{Float64Add, LoadDataViewByteLength, Node, NodeBase, ValueNode};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_FLOAT64_ADD, ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH,
    FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH, KnownNodeAspects, KnownNodeAspectsDeleter,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{PostProcessGraph, ReachableExceptionHandlerTracker};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::PreProcessGraph;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducerMaglevGraphOptimizer};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_graph_processor_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl MaglevGraphProcessorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) = &raw const MAGLEV_GRAPH_PROCESSOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }

    #[inline]
    pub unsafe fn run_subgraph_test<Function: Copy>(this: *mut Self, body: *mut Function)
    where
        Function: Call,
    {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            script,
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaglevGraphBuilder::build(graph_builder)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, tracker));
        rt::object!(
            optimizer = MaglevGraphOptimizer::construct(graph, kna_processor, std::ptr::null_mut::<NodeRanges>())
        );
        rt::object!(
            reducer = MaglevReducerMaglevGraphOptimizer::construct(
                optimizer,
                graph,
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow())
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                        graph
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::index(Graph::blocks(graph), 0);
        MaglevReducerMaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducerMaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::make(Graph::kna_pool(graph)),
        );
        <Function as Call>::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTest),
    pub setup: unsafe fn(*mut MaglevGraphProcessorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_VTABLE: rt::Const<(rt::VTable<MaglevGraphProcessorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevGraphProcessorTestVtable {
            destroy: MaglevGraphProcessorTest::destroy,
            delete: |p0| unsafe {
                MaglevGraphProcessorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventRecorder {
    pub log: VectorStringAllocator,
}

impl EventRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { log: VectorStringAllocator::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringAllocator::destroy_2(&raw mut (*this).log); }
}

impl rt::Destroy for EventRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut EventRecorder) { EventRecorder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstBackwardProcessor {
    pub recorder: *mut EventRecorder,
}

impl FirstBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder } }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"First::PreProcessGraph".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"First::PostProcessGraph".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"First::PreProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"First::PostProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(t.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        ProcessResult::Continue
    }
}

impl PreProcessBasicBlock for FirstBackwardProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FirstBackwardProcessor::pre_process_basic_block(this, block)
    }
}

impl PostProcessBasicBlock for FirstBackwardProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FirstBackwardProcessor::post_process_basic_block(this, block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecondBackwardProcessor {
    pub recorder: *mut EventRecorder,
}

impl SecondBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder } }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Second::PreProcessGraph".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Second::PostProcessGraph".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Second::PreProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Second::PostProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).recorder).log, {
                <basic_string<i8>>::construct_with_s(t.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        ProcessResult::Continue
    }
}

impl PreProcessGraph for SecondBackwardProcessor {
    #[inline(always)]
    unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        SecondBackwardProcessor::pre_process_graph(this, graph)
    }
}

impl PostProcessGraph for SecondBackwardProcessor {
    #[inline(always)]
    unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        SecondBackwardProcessor::post_process_graph(this, graph)
    }
}

impl PreProcessBasicBlock for SecondBackwardProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        SecondBackwardProcessor::pre_process_basic_block(this, block)
    }
}

impl PostProcessBasicBlock for SecondBackwardProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        SecondBackwardProcessor::post_process_basic_block(this, block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        let script: *const i8 = c"\n    function f(a, b) { return a + b; }\n    %PrepareFunctionForOptimization(f);\n    f(1, 2);\n    (f)\n  ".as_ptr();
        let function = WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
            this as *mut WithInternalIsolateMixinTestWithContext,
            script,
        );
        rt::scoped!(
            UniquePtrMaglevCompilationInfo,
            info = MaglevCompilationInfo::make(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                function,
                BytecodeOffset::none()
            )
        );
        let graph = Graph::make(info.get());
        rt::object!(
            persistent_scope = PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                MaglevCompilationInfo::toplevel_compilation_unit(info.arrow()),
                graph,
                std::ptr::null_mut::<MaglevCallerDetails>()
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MaglevGraphBuilder::build(graph_builder)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::scoped!(EventRecorder, recorder = EventRecorder::new());
        let mut processor = GraphBackwardProcessorFirstBackwardProcessor::new(
            FirstBackwardProcessor::new(&raw mut recorder),
            SecondBackwardProcessor::new(&raw mut recorder),
        );
        GraphBackwardProcessorFirstBackwardProcessor::process_graph(&raw mut processor, graph);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorStringAllocator::empty(&raw const recorder.log)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder.log.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // PreProcessGraph should run First then Second.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 23]>(
                &raw mut gtest_ar,
                c"recorder.log[0]".as_ptr(),
                c"\"First::PreProcessGraph\"".as_ptr(),
                VectorStringAllocator::index(&raw mut recorder.log, 0),
                rt::literal(b"First::PreProcessGraph\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 24]>(
                &raw mut gtest_ar,
                c"recorder.log[1]".as_ptr(),
                c"\"Second::PreProcessGraph\"".as_ptr(),
                VectorStringAllocator::index(&raw mut recorder.log, 1),
                rt::literal(b"Second::PreProcessGraph\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // PostProcessGraph should run Second then First (reverse order).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 25]>(
                &raw mut gtest_ar,
                c"recorder.log[recorder.log.size() - 2]".as_ptr(),
                c"\"Second::PostProcessGraph\"".as_ptr(),
                VectorStringAllocator::index(
                    &raw mut recorder.log,
                    VectorStringAllocator::size(&raw const recorder.log).wrapping_sub(2),
                ),
                rt::literal(b"Second::PostProcessGraph\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GraphBackwardMultiProcessorOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrMaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest>,
                >(TestFactoryImplVtable::<
                    MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest,
                >::new_maglev_graph_processor_test_graph_backward_multi_processor_order_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_GRAPH_BACKWARD_MULTI_PROCESSOR_ORDER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest),
    pub setup: unsafe fn(
        *mut MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_GRAPH_BACKWARD_MULTI_PROCESSOR_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTestVtable {
        destroy: MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        MaglevGraphProcessorTest::run_subgraph_test::<
            MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure,
        >(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure { this_: this },
        );
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_loop_header_available_expressions_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopHeaderAvailableExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrMaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest>,
                >(TestFactoryImplVtable::<
                    MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest,
                >::new_maglev_graph_processor_test_loop_header_available_expressions_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure {
    pub this_: *mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest,
}

impl MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        let object =
            MaglevReducerMaglevGraphOptimizer::get_root_constant(reducer, RootIndex::UndefinedValue) as *mut ValueNode;
        let load = MaglevReducerMaglevGraphOptimizer::add_new_node_no_input_conversion_load_data_view_byte_length(
            reducer,
            initializer_list::<*mut ValueNode> {
                __begin: &[object] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size: 1,
            },
        );
        let value =
            &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant(reducer, 1.0)).base.base.base.base;
        let pure = MaglevReducerMaglevGraphOptimizer::add_new_node_no_input_conversion_float64_add(
            reducer,
            initializer_list::<*mut ValueNode> {
                __begin: &[value, value] as *const [*mut ValueNode; 2] as *const *mut ValueNode,
                __size: 2,
            },
        );
        let mut load_inputs = array::<*mut ValueNode, 1> { __elems: [object] };
        let mut pure_inputs = array::<*mut ValueNode, 2> { __elems: [value, value] };
        rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, backedge = KnownNodeAspects::make(Graph::kna_pool(MaglevReducerMaglevGraphOptimizer::graph(reducer))));
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for loop_has_effects in rt::values(range.begin(), range.end()) {
                {
                    let mut t_2 = rt::room!([bool; 2]);
                    *(&raw mut t_2 as *mut bool) = false;
                    *(&raw mut t_2 as *mut bool).add(1) = true;
                    let range_2 = initializer_list::<bool> { __begin: &raw mut t_2 as *const bool, __size: 2 };
                    for stale in rt::values(range_2.begin(), range_2.end()) {
                        rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, forward = KnownNodeAspects::make(Graph::kna_pool(MaglevReducerMaglevGraphOptimizer::graph(reducer))));
                        KnownNodeAspects::add_expression::<
                            LoadDataViewByteLength,
                            { ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                        >(forward.arrow(), 1, load);
                        KnownNodeAspects::add_expression::<Float64Add, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>(
                            forward.arrow(),
                            2,
                            pure,
                        );
                        if stale {
                            KnownNodeAspects::increment_effect_epoch(forward.arrow());
                        }
                        KnownNodeAspects::merge_for_loop(
                            forward.arrow(),
                            backedge.deref(),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                (*this).this_ as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ),
                            std::ptr::null::<LoopEffects>(),
                            loop_has_effects,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<*mut LoadDataViewByteLength, *mut LoadDataViewByteLength>(
                                &raw mut gtest_ar,
                                c"!loop_has_effects && !stale ? load : nullptr".as_ptr(),
                                c"forward->FindExpression<LoadDataViewByteLength>(1, load_inputs)".as_ptr(),
                                &if !loop_has_effects && !stale {
                                    load
                                } else {
                                    std::ptr::null_mut::<LoadDataViewByteLength>()
                                },
                                &KnownNodeAspects::find_expression_u32_6::<
                                    LoadDataViewByteLength,
                                    { NodeBase::OPCODE_OF_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                                    { FIND_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 },
                                >(forward.arrow(), 1, &raw mut load_inputs),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct(
                                        t_4.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        185,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_4.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<*mut Float64Add, *mut Float64Add>(
                                &raw mut gtest_ar,
                                c"pure".as_ptr(),
                                c"forward->FindExpression<Float64Add>(2, pure_inputs)".as_ptr(),
                                &raw const pure,
                                &KnownNodeAspects::find_expression::<
                                    2,
                                    Float64Add,
                                    { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 },
                                >(forward.arrow(), 2, &raw mut pure_inputs),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct(
                                        t_4.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        186,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_4.live(), a);
                                }
                            }
                        }
                    }
                }
            }
        }
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(reducer);
    }
}

impl MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest),
    pub setup: unsafe fn(
        *mut MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestVtable {
        destroy: MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock);
}

impl Call for MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestTestBodyClosure::call(this, reducer, block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MaglevGraphProcessorTest::run_subgraph_test::<
            MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure,
        >(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_buffer_stashing_nodes_from_before_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubgraphBufferStashingNodesFromBefore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest>>(TestFactoryImplVtable::<MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest>::new_maglev_graph_processor_test_subgraph_buffer_stashing_nodes_from_before_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure {
    pub _empty: u8,
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevReducerMaglevGraphOptimizer::set_new_node_position(reducer, BasicBlockPosition::end());
        MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
            reducer,
            initializer_list::<*mut ValueNode>::new(),
            &mut 1.0,
        );
        let original_nodes_size = ZoneVector::<*mut Node>::size(BasicBlock::nodes(block));
        {
            // Top-level Subgraph directly instantiated in C++. Stashes buffered
            // nodes.
            rt::object!(top_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"original_nodes_size".as_ptr(),
                    c"block->nodes().size()".as_ptr(),
                    &raw const original_nodes_size,
                    &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                // Nested Subgraph directly instantiated in C++.
                rt::object!(nested_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            }
        }
        // Destruction of empty top-level Subgraph leaves block->nodes()
        // unmutated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"original_nodes_size".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &raw const original_nodes_size,
                &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(reducer);
    }
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest),
    pub setup: unsafe fn(
        *mut MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestVtable {
        destroy: MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestTestBodyClosure::call(this, reducer, block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    pub unsafe fn test_body(this: *mut Self) {
        MaglevGraphProcessorTest::run_subgraph_test::<
            MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure,
        >(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_buffer_stashing_nested_parent_and_child_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubgraphBufferStashingNestedParentAndChild".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest>>(TestFactoryImplVtable::<MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest>::new_maglev_graph_processor_test_subgraph_buffer_stashing_nested_parent_and_child_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure {
    pub _empty: u8,
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::object!(parent_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
                reducer,
                initializer_list::<*mut ValueNode>::new(),
                &mut 2.0,
            );
            {
                rt::object!(child_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
                    reducer,
                    initializer_list::<*mut ValueNode>::new(),
                    &mut 3.0,
                );
            }
        }
        // Non-empty subgraphs recorded pending splices cleanly.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        MaglevReducerMaglevGraphOptimizer::has_pending_splice(reducer)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(reducer);
    }
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest),
    pub setup: unsafe fn(
        *mut MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestVtable {
        destroy: MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestTestBodyClosure::call(
            this, reducer, block,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        MaglevGraphProcessorTest::run_subgraph_test::<
            MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure,
        >(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_empty_top_level_with_nested_non_empty_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubgraphEmptyTopLevelWithNestedNonEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            UniquePtrMaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest>>(TestFactoryImplVtable::<MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest>::new_maglev_graph_processor_test_subgraph_empty_top_level_with_nested_non_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure {
    pub _empty: u8,
}

impl MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        // Emit node before top_sg.
        MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
            reducer,
            initializer_list::<*mut ValueNode>::new(),
            &mut 1.0,
        );
        let original_nodes_size = ZoneVector::<*mut Node>::size(BasicBlock::nodes(block));
        {
            rt::object!(top_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            {
                rt::object!(child_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
                    reducer,
                    initializer_list::<*mut ValueNode>::new(),
                    &mut 4.0,
                );
            }
        }
        // Destruction of top_sg restored outer node buffer and flushed it
        // during splice creation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"original_nodes_size + 1".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &original_nodes_size.wrapping_add(1),
                &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        MaglevReducerMaglevGraphOptimizer::has_pending_splice(reducer)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(reducer);
    }
}

impl MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest),
    pub setup: unsafe fn(
        *mut MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestVtable {
        destroy: MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestTestBodyClosure::call(this, reducer, block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphAbruptExitTest {
    pub base: MaglevGraphProcessorTest,
}

impl MaglevGraphProcessorTestSubgraphAbruptExitTest {
    pub unsafe fn test_body(this: *mut Self) {
        MaglevGraphProcessorTest::run_subgraph_test::<MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure>(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_abrupt_exit_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevGraphProcessorTestSubgraphAbruptExitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubgraphAbruptExit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            get_type_id_maglev_graph_processor_test(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrMaglevGraphProcessorTestSubgraphAbruptExitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevGraphProcessorTestSubgraphAbruptExitTest>>(TestFactoryImplVtable::<MaglevGraphProcessorTestSubgraphAbruptExitTest>::new_maglev_graph_processor_test_subgraph_abrupt_exit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure {
    pub _empty: u8,
}

impl MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::object!(sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            MaglevReducerMaglevGraphOptimizer::add_new_node_float64_constant(
                reducer,
                initializer_list::<*mut ValueNode>::new(),
                &mut 5.0,
            );
            // Abrupt exit path (e.g. Throw/Deopt) flushes nodes before setting
            // current_block to null.
            MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(reducer);
            MaglevReducerMaglevGraphOptimizer::set_current_block(reducer, std::ptr::null_mut::<BasicBlock>());
        }
        // Destructor of abrupt exit subgraph completes cleanly.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"block".as_ptr(),
                c"reducer.current_block()".as_ptr(),
                &raw const block,
                &MaglevReducerMaglevGraphOptimizer::current_block(reducer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl MaglevGraphProcessorTestSubgraphAbruptExitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevGraphProcessorTest::construct(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevGraphProcessorTest::destroy(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphAbruptExitTestVtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest),
    pub set_up: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest),
    pub tear_down: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest),
    pub test_body: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest),
    pub setup: unsafe fn(*mut MaglevGraphProcessorTestSubgraphAbruptExitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTestSubgraphAbruptExitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphAbruptExitTestVtable {
        destroy: MaglevGraphProcessorTestSubgraphAbruptExitTest::destroy,
        delete: |p0| unsafe {
            MaglevGraphProcessorTestSubgraphAbruptExitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevGraphProcessorTestSubgraphAbruptExitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevGraphProcessorTestSubgraphAbruptExitTestTestBodyClosure::call(this, reducer, block)
    }
}
