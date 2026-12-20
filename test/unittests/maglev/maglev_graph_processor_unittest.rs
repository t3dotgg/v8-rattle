// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-processor-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2088_22088, __Cr_unique_ptr_594b_6594b, make_unique_T_712, unique_ptr_1c5a, unique_ptr_1ff0,
    unique_ptr_705c, unique_ptr_PersistentHandles, unique_ptr_f570,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphBackwardProcessor_ad07, ProcessResult, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{Float64Add, LoadDataViewByteLength, Node, NodeBase, ValueNode};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspects_AddExpression_Float64Add_op,
    KnownNodeAspects_AddExpression_LoadDataViewByteLength_op,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_MaglevGraphOptimizer};
use crate::src::objects::js_function::JSFunction;
use crate::src::roots::roots::root_index;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_MaglevGraphProcessorTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest),
    pub Setup: unsafe fn(*mut MaglevGraphProcessorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_VTABLE: rt::Const<(rt::VTable<MaglevGraphProcessorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevGraphProcessorTest_vtable {
            destroy: MaglevGraphProcessorTest::dtor,
            delete: |p0| unsafe {
                MaglevGraphProcessorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MaglevGraphProcessorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const MaglevGraphProcessorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_18aaf(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda,
    ) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(tracker, graph);
        let _tracker = rt::guard(tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::local!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                    graph,
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_e4374(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda,
    ) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(tracker, graph);
        let _tracker = rt::guard(tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::local!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                    graph,
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_71cea(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda,
    ) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(tracker, graph);
        let _tracker = rt::guard(tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::local!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                    graph,
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda::call(
            body, reducer, block,
        );
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_20016(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda,
    ) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(tracker, graph);
        let _tracker = rt::guard(tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::local!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                    graph,
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda::call(
            body, reducer, block,
        );
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_a8008(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda,
    ) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(tracker, ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(tracker, graph);
        let _tracker = rt::guard(tracker);
        rt::local!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::local!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::local!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut BasicBlock>::empty(Graph::blocks(
                    graph,
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *ZoneVector::<*mut BasicBlock>::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventRecorder {
    pub log: vector_string,
}

impl rt::Destroy for EventRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut EventRecorder) { EventRecorder::dtor(this) }
}

impl EventRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { log: vector_string::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).log); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstBackwardProcessor {
    pub recorder_: *mut EventRecorder,
}

impl FirstBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder_: recorder } }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"First::PreProcessGraph".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"First::PostProcessGraph".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"First::PreProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"First::PostProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecondBackwardProcessor {
    pub recorder_: *mut EventRecorder,
}

impl SecondBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder_: recorder } }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"Second::PreProcessGraph".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"Second::PostProcessGraph".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Second::PreProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Second::PostProcessBasicBlock".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        {
            rt::temp!(t_1, basic_string<i8>);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable {
        destroy: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope =
            rt::scoped(HandleScope::new(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )));
        let script: *const i8 = c"\n    function f(a, b) { return a + b; }\n    %PrepareFunctionForOptimization(f);\n    f(1, 2);\n    (f)\n  ".as_ptr();
        let function = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
            JSFunction,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, script);
        let mut info = MaglevCompilationInfo::New(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        rt::local!(persistent_scope, PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            persistent_scope,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _persistent_scope = rt::guard(persistent_scope);
        rt::local!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            )),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut recorder = EventRecorder::new();
        let _recorder = rt::guard(&raw mut recorder);
        let mut processor = GraphBackwardProcessor_ad07::new_d26c(
            FirstBackwardProcessor::new(&raw mut recorder),
            SecondBackwardProcessor::new(&raw mut recorder),
        );
        GraphBackwardProcessor_ad07::maglev_ProcessGraph_Graph_ptr_76e9f(&raw mut processor, graph);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_string::empty(&raw const recorder.log)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder.log.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        // PreProcessGraph should run First then Second.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<23>(
                &raw mut gtest_ar,
                c"recorder.log[0]".as_ptr(),
                c"\"First::PreProcessGraph\"".as_ptr(),
                vector_string::op_index(&raw mut recorder.log, 0),
                c"First::PreProcessGraph".as_ptr() as *const [i8; 23],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<24>(
                &raw mut gtest_ar,
                c"recorder.log[1]".as_ptr(),
                c"\"Second::PreProcessGraph\"".as_ptr(),
                vector_string::op_index(&raw mut recorder.log, 1),
                c"Second::PreProcessGraph".as_ptr() as *const [i8; 24],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // PostProcessGraph should run Second then First (reverse order).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<25>(
                &raw mut gtest_ar,
                c"recorder.log[recorder.log.size() - 2]".as_ptr(),
                c"\"Second::PostProcessGraph\"".as_ptr(),
                vector_string::op_index(
                    &raw mut recorder.log,
                    vector_string::size(&raw const recorder.log).wrapping_sub(2),
                ),
                c"Second::PostProcessGraph".as_ptr() as *const [i8; 25],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0 as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_() {
    *MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_594b_6594b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GraphBackwardMultiProcessorOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_594b_6594b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test>,
                >(TestFactoryImpl::<
                    MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test,
                >::internal_new_fa9b77b100192b4c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable {
        destroy: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_18aaf(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda { this_: this },
        );
    }
}

pub static MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_() {
    *MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_705c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopHeaderAvailableExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_705c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test>,
                >(TestFactoryImpl::<
                    MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test,
                >::internal_new_7530f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda {
    pub this_: *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test,
}

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        let object =
            MaglevReducer_MaglevGraphOptimizer::GetRootConstant(reducer, root_index::kUndefinedValue) as *mut ValueNode;
        let load = MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_LoadDataViewByteLength(
            reducer,
            initializer_list::<*mut ValueNode> {
                __begin_: &[object] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        );
        let value =
            &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(reducer, 1.0)).base.base.base.base;
        let pure = MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_Float64Add(
            reducer,
            initializer_list::<*mut ValueNode> {
                __begin_: &[value, value] as *const [*mut ValueNode; 2] as *const *mut ValueNode,
                __size_: 2,
            },
        );
        let mut load_inputs = __Cr_array_b7f31::<*mut ValueNode, 1> { __elems_: [object] };
        let mut pure_inputs = __Cr_array_b7f31::<*mut ValueNode, 2> { __elems_: [value, value] };
        let mut backedge = KnownNodeAspects::New(Graph::kna_pool(MaglevReducer_MaglevGraphOptimizer::graph(reducer)));
        let _backedge = rt::guard(&raw mut backedge);
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for loop_has_effects in rt::values(range_1.begin(), range_1.end()) {
                {
                    let mut t_2 = rt::room!([bool; 2]);
                    *(&raw mut t_2 as *mut bool) = false;
                    *(&raw mut t_2 as *mut bool).add(1) = true;
                    let range_2 = initializer_list::<bool> { __begin_: &raw mut t_2 as *const bool, __size_: 2 };
                    for stale in rt::values(range_2.begin(), range_2.end()) {
                        let mut forward =
                            KnownNodeAspects::New(Graph::kna_pool(MaglevReducer_MaglevGraphOptimizer::graph(reducer)));
                        let _forward = rt::guard(&raw mut forward);
                        KnownNodeAspects::AddExpression::<
                            LoadDataViewByteLength,
                            { KnownNodeAspects_AddExpression_LoadDataViewByteLength_op },
                        >(forward.op_arrow(), 1, load);
                        KnownNodeAspects::AddExpression::<Float64Add, { KnownNodeAspects_AddExpression_Float64Add_op }>(
                            forward.op_arrow(),
                            2,
                            pure,
                        );
                        if stale {
                            KnownNodeAspects::increment_effect_epoch(forward.op_arrow());
                        }
                        KnownNodeAspects::MergeForLoop(
                            forward.op_arrow(),
                            backedge.op_deref(),
                            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                            std::ptr::null::<LoopEffects>(),
                            loop_has_effects,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<LoadDataViewByteLength>(
                                &raw mut gtest_ar,
                                c"!loop_has_effects && !stale ? load : nullptr".as_ptr(),
                                c"forward->FindExpression<LoadDataViewByteLength>(1, load_inputs)".as_ptr(),
                                &if !loop_has_effects && !stale {
                                    load
                                } else {
                                    std::ptr::null_mut::<LoadDataViewByteLength>()
                                },
                                &KnownNodeAspects::FindExpression_LoadDataViewByteLength(
                                    forward.op_arrow(),
                                    1,
                                    &raw mut load_inputs,
                                ),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::ctor(t_3.p());
                                    let a_4 = t_3.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_5.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        185,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_5.live(), a_4);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Float64Add>(
                                &raw mut gtest_ar,
                                c"pure".as_ptr(),
                                c"forward->FindExpression<Float64Add>(2, pure_inputs)".as_ptr(),
                                &raw const pure,
                                &KnownNodeAspects::maglev_FindExpression_u32_T_693_fba23::<
                                    2,
                                    Float64Add,
                                    { NodeBase::opcode_of_Float64Add },
                                >(forward.op_arrow(), 2, &raw mut pure_inputs),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_6, Message);
                                    rt::temp!(t_8, AssertHelper);
                                    Message::ctor(t_6.p());
                                    let a_7 = t_6.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_8.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        186,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
                                }
                            }
                        }
                    }
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_e4374(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ff0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphBufferStashingNodesFromBefore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_1ff0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test>,
                >(TestFactoryImpl::<
                    MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test,
                >::internal_new_58c56());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition(reducer, BasicBlockPosition::End());
        MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
            reducer,
            initializer_list::<*mut ValueNode>::new(),
            &mut 1.0,
        );
        let original_nodes_size = ZoneVector::<*mut Node>::size(BasicBlock::nodes(block));
        {
            // Top-level Subgraph directly instantiated in C++. Stashes buffered
            // nodes.
            rt::local!(top_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(top_sg, reducer, 0);
            let _top_sg = rt::guard(top_sg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"original_nodes_size".as_ptr(),
                    c"block->nodes().size()".as_ptr(),
                    &raw const original_nodes_size,
                    &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                // Nested Subgraph directly instantiated in C++.
                rt::local!(nested_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(nested_sg, reducer, 0);
                let _nested_sg = rt::guard(nested_sg);
            }
        }
        // Destruction of empty top-level Subgraph leaves block->nodes()
        // unmutated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original_nodes_size".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &raw const original_nodes_size,
                &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_71cea(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c5a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphBufferStashingNestedParentAndChild".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_1c5a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test>,
                >(TestFactoryImpl::<
                    MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test,
                >::internal_new_32523());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::local!(parent_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(parent_sg, reducer, 0);
            let _parent_sg = rt::guard(parent_sg);
            MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                reducer,
                initializer_list::<*mut ValueNode>::new(),
                &mut 2.0,
            );
            {
                rt::local!(child_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(child_sg, reducer, 0);
                let _child_sg = rt::guard(child_sg);
                MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                    reducer,
                    initializer_list::<*mut ValueNode>::new(),
                    &mut 3.0,
                );
            }
        }
        // Non-empty subgraphs recorded pending splices cleanly.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(
                    reducer,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_20016(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f570);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphEmptyTopLevelWithNestedNonEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            unique_ptr_f570::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test>,
                >(TestFactoryImpl::<
                    MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test,
                >::internal_new_5fcdb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        // Emit node before top_sg.
        MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
            reducer,
            initializer_list::<*mut ValueNode>::new(),
            &mut 1.0,
        );
        let original_nodes_size = ZoneVector::<*mut Node>::size(BasicBlock::nodes(block));
        {
            rt::local!(top_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(top_sg, reducer, 0);
            let _top_sg = rt::guard(top_sg);
            {
                rt::local!(child_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(child_sg, reducer, 0);
                let _child_sg = rt::guard(child_sg);
                MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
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
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original_nodes_size + 1".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &original_nodes_size.wrapping_add(1),
                &ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(
                    reducer,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub Setup:
        unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphAbruptExit_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphAbruptExit_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphAbruptExit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphAbruptExit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphAbruptExit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_a8008(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2088_22088);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphAbruptExit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<MaglevGraphProcessorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            __Cr_unique_ptr_2088_22088::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevGraphProcessorTest_SubgraphAbruptExit_Test>>(
                    TestFactoryImpl::<MaglevGraphProcessorTest_SubgraphAbruptExit_Test>::internal_new_4a2d1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::local!(sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(sg, reducer, 0);
            let _sg = rt::guard(sg);
            MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                reducer,
                initializer_list::<*mut ValueNode>::new(),
                &mut 5.0,
            );
            // Abrupt exit path (e.g. Throw/Deopt) flushes nodes before setting
            // current_block to null.
            MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
            MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, std::ptr::null_mut::<BasicBlock>());
        }
        // Destructor of abrupt exit subgraph completes cleanly.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"block".as_ptr(),
                c"reducer.current_block()".as_ptr(),
                &raw const block,
                &MaglevReducer_MaglevGraphOptimizer::current_block(reducer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}
