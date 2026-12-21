// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-processor-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest,
    UniquePtrMaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest,
    UniquePtrMaglevGraphProcessorTestSubgraphAbruptExitTest,
    UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest,
    UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest,
    UniquePtrMaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::common::operation::Operation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphBackwardProcessor, NodeMultiProcessor, ProcessResult,
};
use crate::src::maglev::maglev_ir::{Float64Add, Float64BinaryNode, LoadDataViewByteLength, NodeBase, ValueNode};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_FLOAT64_ADD, ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH, KnownNodeAspects,
    KnownNodeAspectsDeleter,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::{
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_FLOAT64_ADD, BasicBlockPosition, MaglevReducerMaglevGraphOptimizer,
};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_graph_processor_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_true, expect_eq,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(MaglevGraphProcessorTest, base: TestWithNativeContextAndZone);

impl MaglevGraphProcessorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_GRAPH_PROCESSOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }

    #[inline]
    pub unsafe fn run_subgraph_test(
        &self,
        body: impl Fn(Ptr<MaglevReducerMaglevGraphOptimizer>, Ptr<BasicBlock>) + Copy,
    ) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let script = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".p();
        let function = self.run_js_js_function(script);
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(self.isolate(), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(self.isolate()));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                self.isolate().as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        assert_true!(
            graph_builder.build(),
            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
            c"graph_builder.Build()",
            43
        );
        rt::object!(tracker = ReachableExceptionHandlerTracker::construct(graph));
        rt::object!(kna_processor = RecomputeKnownNodeAspectsProcessor::construct(graph, tracker));
        rt::object!(optimizer = MaglevGraphOptimizer::construct(graph, kna_processor, Ptr::null()));
        rt::object!(
            reducer = MaglevReducerMaglevGraphOptimizer::construct(optimizer, graph, info.toplevel_compilation_unit())
        );
        assert_false!(
            graph.blocks().empty(),
            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
            c"graph->blocks().empty()",
            51
        );
        let block = *graph.blocks().index_mut(0);
        reducer.set_current_block(block);
        reducer.set_known_node_aspects(KnownNodeAspects::make(graph.kna_pool()));
        body(reducer, block);
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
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
        type_info: ptr::null(),
        slots: MaglevGraphProcessorTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventRecorder {
    pub log: vector<string, allocator<string>>,
}

impl EventRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { log: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.log.destroy_2(); }
}

impl rt::Destroy for EventRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut EventRecorder) { EventRecorder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstBackwardProcessor {
    pub recorder: Ptr<EventRecorder>,
}

impl FirstBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: Ptr<EventRecorder>) -> Self { Self { recorder } }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"First::PreProcessGraph".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"First::PostProcessGraph".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"First::PreProcessBasicBlock".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"First::PostProcessBasicBlock".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"First::Process".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecondBackwardProcessor {
    pub recorder: Ptr<EventRecorder>,
}

impl SecondBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: Ptr<EventRecorder>) -> Self { Self { recorder } }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"Second::PreProcessGraph".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"Second::PostProcessGraph".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"Second::PreProcessBasicBlock".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"Second::PostProcessBasicBlock".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        self.recorder.log.push_back(Ptr::to(
            &mut rt::scoped(string::with_value(c"Second::Process".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
        let script = c"\n    function f(a, b) { return a + b; }\n    %PrepareFunctionForOptimization(f);\n    f(1, 2);\n    (f)\n  ".p();
        let function = TestWithNativeContext::run_js_js_function(self, script);
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), function, BytecodeOffset::none()));
        let graph = Graph::make(info.get());
        rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
        rt::object!(
            graph_builder = MaglevGraphBuilder::construct(
                TestWithNativeContext::isolate(self).as_local_isolate(),
                info.toplevel_compilation_unit(),
                graph,
                Ptr::null()
            )
        );
        assert_true!(
            graph_builder.build(),
            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
            c"graph_builder.Build()",
            145
        );
        rt::scoped!(EventRecorder, recorder = EventRecorder::new());
        let processor =
            GraphBackwardProcessor::<NodeMultiProcessor<FirstBackwardProcessor, SecondBackwardProcessor>>::new(
                FirstBackwardProcessor::new(recorder.p()),
                SecondBackwardProcessor::new(recorder.p()),
            );
        processor.process_graph(graph);
        assert_false!(
            recorder.log.empty(),
            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
            c"recorder.log.empty()",
            153
        );
        // PreProcessGraph should run First then Second.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 23], ()>(c"recorder.log[0]".p(), c"\"First::PreProcessGraph\"".p(), recorder.log.index_mut(0), Ptr::new(rt::literal(b"First::PreProcessGraph\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(),
                        155,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 24], ()>(c"recorder.log[1]".p(), c"\"Second::PreProcessGraph\"".p(), recorder.log.index_mut(1), Ptr::new(rt::literal(b"Second::PreProcessGraph\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(),
                        156,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // PostProcessGraph should run Second then First (reverse order).
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 25], ()>(c"recorder.log[recorder.log.size() - 2]".p(), c"\"Second::PostProcessGraph\"".p(), recorder.log.index_mut(recorder.log.size().wrapping_sub(2)), Ptr::new(rt::literal(b"Second::PostProcessGraph\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(),
                        158,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"GraphBackwardMultiProcessorOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 128), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest>(TestFactoryImpl::<MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest>::new_maglev_graph_processor_test_graph_backward_multi_processor_order_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_PROCESSOR_TEST_GRAPH_BACKWARD_MULTI_PROCESSOR_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestGraphBackwardMultiProcessorOrderTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    pub unsafe fn test_body(&self) {
        self.run_subgraph_test(move |reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, block: Ptr<BasicBlock>| {
            let object = reducer.get_root_constant(RootIndex::UndefinedValue).cast::<ValueNode>();
            let load = reducer.add_new_node_no_input_conversion_load_data_view_byte_length(initializer_list::of(&[object]));
            let value = reducer.get_float64_constant(1.0).base.base.base.base.p();
            let pure = reducer.add_new_node_no_input_conversion_value_node_2::<Float64Add, Float64BinaryNode<Float64Add, { Operation::Add as u8 }>, { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_FLOAT64_ADD as u16 }, { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 }, Float64BinaryNode<Float64Add, { Operation::Add as u8 }>, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>(initializer_list::of(&[value, value]));
            let mut load_inputs = array::<Ptr<ValueNode>, 1> { __elems: [object] };
            let mut pure_inputs = array::<Ptr<ValueNode>, 2> { __elems: [value, value] };
            rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, backedge = KnownNodeAspects::make(reducer.graph().kna_pool()));
            {
                let mut t = rt::room!([bool; 2]);
                *t.p().cast::<bool>().m() = false;
                *t.p().cast::<bool>().add(1).m() = true;
                let range = initializer_list::<bool>::of(t.p().raw());
                for loop_has_effects in rt::values(range.begin(), range.end()) {
                    let mut t_2 = rt::room!([bool; 2]);
                    *t_2.p().cast::<bool>().m() = false;
                    *t_2.p().cast::<bool>().add(1).m() = true;
                    let range_2 = initializer_list::<bool>::of(t_2.p().raw());
                    for stale in rt::values(range_2.begin(), range_2.end()) {
                        rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, forward = KnownNodeAspects::make(reducer.graph().kna_pool()));
                        forward.add_expression::<_, { ADD_EXPRESSION_OP_LOAD_DATA_VIEW_BYTE_LENGTH as u16 }>(1, load);
                        forward.add_expression::<_, { ADD_EXPRESSION_OP_FLOAT64_ADD as u16 }>(2, pure);
                        if stale {
                            forward.increment_effect_epoch();
                        }
                        forward.merge_for_loop(backedge.deref(), self.zone(), Ptr::null(), loop_has_effects);
                        {
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<LoadDataViewByteLength>, Ptr<LoadDataViewByteLength>, ()>(c"!loop_has_effects && !stale ? load : nullptr".p(), c"forward->FindExpression<LoadDataViewByteLength>(1, load_inputs)".p(), Ptr::to(&mut if !loop_has_effects && !stale { load } else { Ptr::null() }), Ptr::to(&mut forward.find_expression_load_data_view_byte_length(1, load_inputs.p()))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t_3 = Message::construct());
                                rt::object!(t_4 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 185, gtest_ar.failure_message()));
                                t_4.assign(t_3);
                            }
                        }
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Float64Add>, Ptr<Float64Add>, ()>(c"pure".p(), c"forward->FindExpression<Float64Add>(2, pure_inputs)".p(), pure.p(), Ptr::to(&mut forward.find_expression::<Float64Add, _, { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 }>(2, pure_inputs.p()))));
                        if !gtest_ar.to_bool() {
                            rt::object!(t_3 = Message::construct());
                            rt::object!(t_4 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 186, gtest_ar.failure_message()));
                            t_4.assign(t_3);
                        }
                    }
                }
            }
            reducer.flush_nodes_to_block();
        });
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_loop_header_available_expressions_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopHeaderAvailableExpressions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 162)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 162), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest>(TestFactoryImpl::<MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest>::new_maglev_graph_processor_test_loop_header_available_expressions_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_PROCESSOR_TEST_LOOP_HEADER_AVAILABLE_EXPRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestLoopHeaderAvailableExpressionsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    pub unsafe fn test_body(&self) {
        self.run_subgraph_test(|reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, block: Ptr<BasicBlock>| {
            reducer.set_new_node_position(BasicBlockPosition::end());
            reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 1.0));
            let original_nodes_size = block.nodes().size();
            {
                // Top-level Subgraph directly instantiated in C++. Stashes buffered
                // nodes.
                rt::object!(top_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                expect_eq!(
                    original_nodes_size.p(),
                    Ptr::to(&mut block.nodes().size()),
                    usize,
                    usize,
                    c"original_nodes_size",
                    c"block->nodes().size()",
                    c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
                    205
                );
                // Nested Subgraph directly instantiated in C++.
                rt::object!(nested_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
            }
            // Destruction of empty top-level Subgraph leaves block->nodes()
            // unmutated.
            expect_eq!(
                original_nodes_size.p(),
                Ptr::to(&mut block.nodes().size()),
                usize,
                usize,
                c"original_nodes_size",
                c"block->nodes().size()",
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
                215
            );
            reducer.flush_nodes_to_block();
        });
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_buffer_stashing_nodes_from_before_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubgraphBufferStashingNodesFromBefore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 193), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest>(TestFactoryImpl::<MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest>::new_maglev_graph_processor_test_subgraph_buffer_stashing_nodes_from_before_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NODES_FROM_BEFORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphBufferStashingNodesFromBeforeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    pub unsafe fn test_body(&self) {
        self.run_subgraph_test(|reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, block: Ptr<BasicBlock>| {
            {
                rt::object!(parent_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 2.0));
                rt::object!(child_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 3.0));
            }
            // Non-empty subgraphs recorded pending splices cleanly.
            expect_true!(
                reducer.has_pending_splice(),
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
                c"reducer.HasPendingSplice()",
                235
            );
            reducer.flush_nodes_to_block();
        });
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_buffer_stashing_nested_parent_and_child_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubgraphBufferStashingNestedParentAndChild".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 221)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 221), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 221), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest>(TestFactoryImpl::<MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest>::new_maglev_graph_processor_test_subgraph_buffer_stashing_nested_parent_and_child_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_BUFFER_STASHING_NESTED_PARENT_AND_CHILD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphBufferStashingNestedParentAndChildTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    pub unsafe fn test_body(&self) {
        self.run_subgraph_test(|reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, block: Ptr<BasicBlock>| {
            // Emit node before top_sg.
            reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 1.0));
            let original_nodes_size = block.nodes().size();
            {
                rt::object!(top_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                rt::object!(child_sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 4.0));
            }
            // Destruction of top_sg restored outer node buffer and flushed it
            // during splice creation.
            expect_eq!(
                Ptr::to(&mut original_nodes_size.wrapping_add(1)),
                Ptr::to(&mut block.nodes().size()),
                usize,
                usize,
                c"original_nodes_size + 1",
                c"block->nodes().size()",
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
                259
            );
            expect_true!(
                reducer.has_pending_splice(),
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc",
                c"reducer.HasPendingSplice()",
                260
            );
            reducer.flush_nodes_to_block();
        });
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_empty_top_level_with_nested_non_empty_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubgraphEmptyTopLevelWithNestedNonEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 241)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 241), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 241), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest>(TestFactoryImpl::<MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest>::new_maglev_graph_processor_test_subgraph_empty_top_level_with_nested_non_empty_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_EMPTY_TOP_LEVEL_WITH_NESTED_NON_EMPTY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphEmptyTopLevelWithNestedNonEmptyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTestSubgraphAbruptExitTest {
    pub base: MaglevGraphProcessorTest,
}

rt::derives!(MaglevGraphProcessorTestSubgraphAbruptExitTest, base: MaglevGraphProcessorTest);

impl MaglevGraphProcessorTestSubgraphAbruptExitTest {
    pub unsafe fn test_body(&self) {
        self.run_subgraph_test(|reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, block: Ptr<BasicBlock>| {
            {
                rt::object!(sg = SubgraphMaglevGraphOptimizer::construct(reducer, 0));
                reducer.add_new_node_float64_constant(initializer_list::new(), Ptr::to(&mut 5.0));
                // Abrupt exit path (e.g. Throw/Deopt) flushes nodes before setting
                // current_block to null.
                reducer.flush_nodes_to_block();
                reducer.set_current_block(Ptr::null());
            }
            // Destructor of abrupt exit subgraph completes cleanly.
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"block".p(), c"reducer.current_block()".p(), block.p(), Ptr::to(&mut reducer.current_block())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 279, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        });
    }
}

pub static MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_graph_processor_test_subgraph_abrupt_exit_test_test_info() {
    *MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevGraphProcessorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubgraphAbruptExit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 266)).0), get_type_id_maglev_graph_processor_test(), SuiteApiResolver::<MaglevGraphProcessorTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 266), SuiteApiResolver::<MaglevGraphProcessorTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".p(), 266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevGraphProcessorTestSubgraphAbruptExitTest>(TestFactoryImpl::<MaglevGraphProcessorTestSubgraphAbruptExitTest>::new_maglev_graph_processor_test_subgraph_abrupt_exit_test())).0).release().cast())
    };
}

impl MaglevGraphProcessorTestSubgraphAbruptExitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevGraphProcessorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_GRAPH_PROCESSOR_TEST_SUBGRAPH_ABRUPT_EXIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevGraphProcessorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MaglevGraphProcessorTestSubgraphAbruptExitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
