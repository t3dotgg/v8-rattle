// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-create-lowering-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{FUNCTION_SCOPE, create_arguments_type};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::frame_states::{OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_BytecodeArray, Handle_HeapObject, Handle_SharedFunctionInfo};
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::contexts::Context;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{IsAllocate, IsBeginRegion, IsFinishRegion, IsNumberConstant};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_9211_712_59211, make_unique_24c2, make_unique_58ca, make_unique_9ae5, make_unique_aa1f,
    make_unique_ab3c, make_unique_f885, unique_ptr_3989, unique_ptr_3b8f, unique_ptr_6b38, unique_ptr_7ecc,
    unique_ptr_8589, unique_ptr_afdc, unique_ptr_b960,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_Matcher_Node_ptr, PredicateFormatterFromMatcher_Matcher_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_Node_ptr, Matcher_f64,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_JSCreateLoweringTest, SuiteApiResolver_JSCreateLoweringTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::unused__;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest {
    pub base: TypedGraphTest,
    pub javascript_: JSOperatorBuilder,
    pub deps_: CompilationDependencies,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest),
    pub delete: unsafe fn(*mut JSCreateLoweringTest),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest),
    pub Setup: unsafe fn(*mut JSCreateLoweringTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_VTABLE: rt::Const<(rt::VTable<JSCreateLoweringTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCreateLoweringTest_vtable {
            destroy: JSCreateLoweringTest::dtor,
            delete: |p0| unsafe {
                JSCreateLoweringTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JSCreateLoweringTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const JSCreateLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        CompilationDependencies::ctor(
            &raw mut (*this).deps_,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const JSCreateLoweringTest_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::dtor(&raw mut (*this).deps_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let mut machine = rt::room!(MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            &raw mut machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        let mut simplified = rt::room!(SimplifiedOperatorBuilder);
        SimplifiedOperatorBuilder::ctor(
            &raw mut simplified,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        rt::large!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            Self::javascript(this),
            &raw mut simplified,
            &raw mut machine,
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut reducer = JSCreateLowering::new(
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        JSCreateLowering::Reduce(&raw mut reducer, node)
    }

    #[inline]
    pub unsafe fn FrameState(
        this: *mut Self,
        shared: Handle_SharedFunctionInfo,
        outer_frame_state: *mut Node,
        parameter_count: i32,
    ) -> *mut Node {
        let state_values = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::StateValues(GraphTest::common(this as *mut GraphTest), 0, SparseInputMask::Dense()),
        );
        TFGraph::NewNode_Node_ptr_8d33(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::FrameState(
                GraphTest::common(this as *mut GraphTest),
                BytecodeOffset::None_(),
                OutputFrameStateCombine::Ignore(),
                CommonOperatorBuilder::CreateFrameStateFunctionInfo(
                    GraphTest::common(this as *mut GraphTest),
                    frame_state_type::kUnoptimizedFunction,
                    parameter_count as u16,
                    0,
                    0,
                    shared,
                    Handle_BytecodeArray::new(),
                ),
            ),
            state_values,
            state_values,
            state_values,
            GraphTest::NumberConstant(this as *mut GraphTest, 0.0),
            GraphTest::UndefinedConstant(this as *mut GraphTest),
            outer_frame_state,
        )
    }

    #[inline]
    pub unsafe fn javascript(this: *mut Self) -> *mut JSOperatorBuilder { &raw mut (*this).javascript_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreate_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreate_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test),
    pub Setup: unsafe fn(*mut JSCreateLoweringTest_JSCreate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreate_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreate_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreate_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = GraphTest::CanonicalHandle_JSFunction_Tagged_JSFunction(
            this as *mut GraphTest,
            Isolate::object_function(TestWithNativeContext::isolate(this as *const TestWithNativeContext)).op_deref(),
        );
        let target = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::HeapConstant(
                GraphTest::common(this as *mut GraphTest),
                &Handle_HeapObject::new_JSFunction(function),
            ),
        );
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_8d33(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::Create(JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest)),
                target,
                target,
                context,
                GraphTest::EmptyFrameState(this as *mut GraphTest),
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        76,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(
                                            t_9.p(),
                                            Map::instance_size(
                                                JSFunction::initial_map(function.op_arrow().op_arrow()).op_arrow(),
                                            ) as f64,
                                        );
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    IsBeginRegion(t_10.p(), {
                                        Matcher_Node_ptr::ctor(t_11.p(), effect);
                                        t_11.live()
                                    });
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_12.p(), control);
                                    t_12.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_13.p(), unused__.p());
                            t_13.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreate_Test_test_info_() {
    *JSCreateLoweringTest_JSCreate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ecc);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_7ecc::release({
                *t_4.p() = make_unique_aa1f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test),
    pub Setup: unsafe fn(
        *mut JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let closure = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::CanonicalHandle_SharedFunctionInfo(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
                    .op_arrow()
                    .op_arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::FrameState(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            1,
        );
        let frame_state_inner =
            JSCreateLoweringTest::FrameState(this as *mut JSCreateLoweringTest, shared, frame_state_outer, 1);
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_7d0a(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateArguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    create_arguments_type::kMappedArguments,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        99,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(t_9.p(), JSSloppyArgumentsObject::kSize as f64);
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_10.p(), unused__.p());
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                    t_11.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_12.p(), unused__.p());
                            t_12.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3b8f);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateArgumentsInlinedMapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_3b8f::release({
                *t_4.p() = __Cr_make_unique_9211_712_59211();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateArgumentsInlinedMapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test),
    pub Setup: unsafe fn(
        *mut JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let closure = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::CanonicalHandle_SharedFunctionInfo(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
                    .op_arrow()
                    .op_arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::FrameState(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            1,
        );
        let frame_state_inner =
            JSCreateLoweringTest::FrameState(this as *mut JSCreateLoweringTest, shared, frame_state_outer, 1);
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_7d0a(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateArguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    create_arguments_type::kUnmappedArguments,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        118,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(t_9.p(), JSStrictArgumentsObject::kSize as f64);
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_10.p(), unused__.p());
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                    t_11.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_12.p(), unused__.p());
                            t_12.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8589);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateArgumentsInlinedUnmapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_8589::release({
                *t_4.p() = make_unique_24c2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateArgumentsInlinedUnmapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test),
    pub Setup: unsafe fn(
        *mut JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let closure = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let context = GraphTest::UndefinedConstant(this as *mut GraphTest);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let shared = GraphTest::CanonicalHandle_SharedFunctionInfo(
            this as *mut GraphTest,
            JSFunction::shared(
                Isolate::regexp_function(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
                    .op_arrow()
                    .op_arrow(),
            ),
        );
        let frame_state_outer = JSCreateLoweringTest::FrameState(
            this as *mut JSCreateLoweringTest,
            shared,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            SharedFunctionInfo::internal_formal_parameter_count_with_receiver(shared.op_arrow().op_arrow()) as i32,
        );
        let frame_state_inner = JSCreateLoweringTest::FrameState(
            this as *mut JSCreateLoweringTest,
            shared,
            frame_state_outer,
            SharedFunctionInfo::internal_formal_parameter_count_with_receiver(shared.op_arrow().op_arrow()) as i32,
        );
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_7d0a(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateArguments(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    create_arguments_type::kRestParameter,
                ),
                closure,
                context,
                frame_state_inner,
                effect,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        141,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(t_9.p(), JSArray::kHeaderSize as f64);
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_10.p(), unused__.p());
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                    t_11.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_12.p(), unused__.p());
                            t_12.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b960);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateArgumentsInlinedRestArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_b960::release({
                *t_4.p() = make_unique_9ae5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateArgumentsInlinedRestArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test),
    pub Setup: unsafe fn(
        *mut JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateFunctionContext(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    JSHeapBroker::empty_scope_info(GraphTest::broker(this as *mut GraphTest)),
                    8,
                    FUNCTION_SCOPE,
                ),
                context,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        158,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(
                                            t_9.p(),
                                            Context::SizeFor(8 + Context::MIN_CONTEXT_SLOTS as i32) as f64,
                                        );
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    IsBeginRegion(t_10.p(), {
                                        Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                        t_11.live()
                                    });
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_12.p(), control);
                                    t_12.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_13.p(), unused__.p());
                            t_13.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b38);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateFunctionContextViaInlinedAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_6b38::release({
                *t_4.p() = make_unique_ab3c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateFunctionContextViaInlinedAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateWithContext_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateWithContext_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test),
    pub Setup: unsafe fn(*mut JSCreateLoweringTest_JSCreateWithContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateWithContext_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateWithContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateWithContext_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateWithContext_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateWithContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateWithContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateWithContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateWithContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let scope_info = JSHeapBroker::empty_function_scope_info(GraphTest::broker(this as *mut GraphTest));
        let object = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Receiver(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_7d0a(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateWithContext(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    scope_info,
                ),
                object,
                context,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        178,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(
                                            t_9.p(),
                                            Context::SizeFor(Context::MIN_CONTEXT_EXTENDED_SLOTS as i32) as f64,
                                        );
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    IsBeginRegion(t_10.p(), {
                                        Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                        t_11.live()
                                    });
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_12.p(), control);
                                    t_12.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_13.p(), unused__.p());
                            t_13.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateWithContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateWithContext_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateWithContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3989);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateWithContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_3989::release({
                *t_4.p() = make_unique_f885();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateWithContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateCatchContext_Test {
    pub base: JSCreateLoweringTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringTest_JSCreateCatchContext_Test_vtable {
    pub destroy: unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test),
    pub delete: unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test),
    pub SetUp: unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test),
    pub TearDown: unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test),
    pub TestBody: unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test),
    pub Setup:
        unsafe fn(*mut JSCreateLoweringTest_JSCreateCatchContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSCreateLoweringTest_JSCreateCatchContext_Test_VTABLE: rt::Const<(
    rt::VTable<JSCreateLoweringTest_JSCreateCatchContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLoweringTest_JSCreateCatchContext_Test_vtable {
        destroy: JSCreateLoweringTest_JSCreateCatchContext_Test::dtor,
        delete: |p0| unsafe {
            JSCreateLoweringTest_JSCreateCatchContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSCreateLoweringTest_JSCreateCatchContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSCreateLoweringTest_JSCreateCatchContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSCreateLoweringTest::ctor(this as *mut JSCreateLoweringTest);
        *(this as *mut *const rt::Table) =
            &raw const JSCreateLoweringTest_JSCreateCatchContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let scope_info = JSHeapBroker::empty_function_scope_info(GraphTest::broker(this as *mut GraphTest));
        let exception = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Receiver(), 0);
        let context = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = JSCreateLoweringTest::Reduce(
            this as *mut JSCreateLoweringTest,
            TFGraph::NewNode_Node_ptr_7d0a(
                GraphTest::graph(this as *mut GraphTest),
                JSOperatorBuilder::CreateCatchContext(
                    JSCreateLoweringTest::javascript(this as *mut JSCreateLoweringTest),
                    scope_info,
                ),
                exception,
                context,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            __size_: 60,
                        },
                        199,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher_f64);
                rt::temp!(t_8, Matcher_Node_ptr);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_6, Matcher_Node_ptr);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsFinishRegion(
                        t_6.p(),
                        {
                            IsAllocate(
                                t_7.p(),
                                {
                                    IsNumberConstant(t_8.p(), {
                                        Matcher_f64::ctor(
                                            t_9.p(),
                                            Context::SizeFor(Context::MIN_CONTEXT_SLOTS as i32 + 1) as f64,
                                        );
                                        t_9.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    IsBeginRegion(t_10.p(), {
                                        Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_11.p(), unused__.p());
                                        t_11.live()
                                    });
                                    t_10.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_12.p(), control);
                                    t_12.live()
                                },
                            );
                            t_7.live()
                        },
                        {
                            Matcher_Node_ptr::ctor_AnythingMatcher_ref_void(t_13.p(), unused__.p());
                            t_13.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"r.replacement()".as_ptr(),
                    &r.replacement(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static JSCreateLoweringTest_JSCreateCatchContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSCreateLoweringTest_JSCreateCatchContext_Test_test_info_() {
    *JSCreateLoweringTest_JSCreateCatchContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afdc);
        string::ctor_0(t_1.p(), c"JSCreateLoweringTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSCreateCatchContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            GetTypeId_JSCreateLoweringTest(),
            SuiteApiResolver_JSCreateLoweringTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver_JSCreateLoweringTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-create-lowering-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_afdc::release({
                *t_4.p() = make_unique_58ca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSCreateLoweringTest_JSCreateCatchContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCreateLoweringTest::dtor(this as *mut JSCreateLoweringTest); }
}
