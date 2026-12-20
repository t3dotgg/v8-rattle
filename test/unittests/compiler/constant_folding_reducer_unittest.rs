// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/constant-folding-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1b74, unique_ptr_5406, unique_ptr_57f0, unique_ptr_70bd, unique_ptr_7139,
    unique_ptr_a81e, unique_ptr_ac22, unique_ptr_efb1,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{IsHeapConstant, IsNumberConstant};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ConstantFoldingReducerTest;
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithDefaultPlatformMixin, WithZoneMixin};
use crate::testing::gmock_support::{IsNaN, IsNaNMatcher};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher_Matcher_Node_ptr, internal_MatcherBaseImpl_cad89,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub static kFloat64Values: rt::Const<[f64; 100]> = rt::Const::new([
    f64::NEG_INFINITY,
    -4.23878e+275,
    -5.82632e+265,
    -6.60355e+220,
    -6.26172e+212,
    -2.56222e+211,
    -4.82408e+201,
    -1.84106e+157,
    -1.63662e+127,
    -1.55772e+100,
    -1.67813e+72,
    -2.3382e+55,
    -3.179e+30,
    -1.441e+09,
    -1.0647e+09,
    -7.99361e+08,
    -5.77375e+08,
    -2.20984e+08,
    -32757.0,
    -13171.0,
    -9.97e03,
    -3984.0,
    -107.0,
    -105.0,
    -92.0,
    -77.0,
    -61.0,
    -0.000208163,
    -1.86685e-06,
    -1.17296e-10,
    -9.26358e-11,
    -5.08004e-60,
    -1.74753e-65,
    -1.06561e-71,
    -5.67879e-79,
    -5.78459e-130,
    -2.90989e-171,
    -7.15489e-243,
    -3.76242e-252,
    -1.05639e-263,
    -4.40497e-267,
    -2.19666e-273,
    -4.9998e-276,
    -5.59821e-278,
    -2.03855e-282,
    -5.99335e-283,
    -7.17554e-284,
    -3.11744e-309,
    -0.0,
    0.0,
    2.22507e-308,
    1.30127e-270,
    7.62898e-260,
    4.00313e-249,
    3.16829e-233,
    1.85244e-228,
    2.03544e-129,
    1.35126e-110,
    1.01182e-106,
    5.26333e-94,
    1.35292e-90,
    2.85394e-83,
    1.78323e-77,
    5.4967e-57,
    1.03207e-25,
    4.57401e-25,
    1.58738e-05,
    2.0,
    125.0,
    2.31e03,
    9636.0,
    14802.0,
    17168.0,
    28945.0,
    29305.0,
    4.81336e+07,
    1.41207e+08,
    4.65962e+08,
    1.40499e+09,
    2.12648e+09,
    8.80006e+30,
    1.4446e+45,
    1.12164e+54,
    2.48188e+89,
    6.71121e+102,
    3.074e+112,
    4.9699e+152,
    5.58383e+166,
    4.30654e+172,
    7.08824e+185,
    9.6586e+214,
    2.028e+223,
    6.63277e+243,
    1.56192e+261,
    1.23202e+269,
    5.72883e+289,
    8.5798e+290,
    1.40256e+294,
    1.79769e+308,
    f64::INFINITY,
]);

pub static kIntegerValues: rt::Const<[f64; 12]> = rt::Const::new([
    f64::NEG_INFINITY,
    -2147483648.0,
    -1000.0,
    -42.0,
    -1.0,
    0.0,
    1.0,
    42.0,
    1000.0,
    2147483647.0,
    4294967295.0,
    f64::INFINITY,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest {
    pub base: TypedGraphTest,
    pub simplified_: SimplifiedOperatorBuilder,
    pub deps_: CompilationDependencies,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest),
    pub Setup: unsafe fn(*mut ConstantFoldingReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_VTABLE: rt::Const<(rt::VTable<ConstantFoldingReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstantFoldingReducerTest_vtable {
            destroy: ConstantFoldingReducerTest::dtor,
            delete: |p0| unsafe {
                ConstantFoldingReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConstantFoldingReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedGraphTest::ctor(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const ConstantFoldingReducerTest_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        CompilationDependencies::ctor(
            &raw mut (*this).deps_,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ConstantFoldingReducerTest_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::dtor(&raw mut (*this).deps_);
        TypedGraphTest::dtor(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        rt::local!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            javascript,
            Self::simplified(this),
            machine,
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(reducer, ConstantFoldingReducer);
        ConstantFoldingReducer::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
        );
        let _reducer = rt::guard(reducer);
        ConstantFoldingReducer::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn UseValue(this: *mut Self, node: *mut Node) -> *mut Node {
        let start = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Start(GraphTest::common(this as *mut GraphTest), 1),
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::NumberConstant(GraphTest::common(this as *mut GraphTest), 0.0),
        );
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            node,
            start,
            start,
        )
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithMinusZero_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithMinusZero_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test),
    pub Setup: unsafe fn(
        *mut ConstantFoldingReducerTest_ParameterWithMinusZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ParameterWithMinusZero_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ParameterWithMinusZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ParameterWithMinusZero_Test_vtable {
        destroy: ConstantFoldingReducerTest_ParameterWithMinusZero_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ParameterWithMinusZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ParameterWithMinusZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ParameterWithMinusZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ParameterWithMinusZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let node = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Constant(
                -0.0,
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        93,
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
                rt::temp!(t_7, Matcher<f64, f64>);
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsNumberConstant(t_6.p(), {
                        Matcher::<f64, f64>::ctor_f64(t_7.p(), -0.0);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let node = GraphTest::Parameter_Type(this as *mut GraphTest, Type::MinusZero(), 0);
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, Matcher<f64, f64>);
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_15.p(), {
                    IsNumberConstant(t_16.p(), {
                        Matcher::<f64, f64>::ctor_f64(t_17.p(), -0.0);
                        t_17.live()
                    });
                    t_16.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_15.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        let node = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Union(
                Type::MinusZero(),
                Type::Constant(
                    0.0,
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ParameterWithMinusZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ParameterWithMinusZero_Test_test_info_() {
    *ConstantFoldingReducerTest_ParameterWithMinusZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efb1);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterWithMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_efb1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ParameterWithMinusZero_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ParameterWithMinusZero_Test>::internal_new_66ca9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ParameterWithMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithNull_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithNull_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test),
    pub Setup:
        unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ParameterWithNull_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ParameterWithNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ParameterWithNull_Test_vtable {
        destroy: ConstantFoldingReducerTest_ParameterWithNull_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ParameterWithNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ParameterWithNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ParameterWithNull_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ParameterWithNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let null = Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            TestWithNativeContext::factory::<WithDefaultPlatformMixin<Test>>(this as *const TestWithNativeContext)
                as *mut FactoryBase<Factory>,
        ));
        let node = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
                GraphTest::broker(this as *mut GraphTest),
                Handle::<Object>::new_T_172::<HeapObject>(null),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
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
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsHeapConstant(t_6.p(), null);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let node = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Null(), 0);
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsHeapConstant(t_15.p(), null);
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ParameterWithNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ParameterWithNull_Test_test_info_() {
    *ConstantFoldingReducerTest_ParameterWithNull_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70bd);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterWithNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_70bd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ParameterWithNull_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ParameterWithNull_Test>::internal_new_f8f0e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ParameterWithNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithNaN_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithNaN_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test),
    pub Setup:
        unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithNaN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ParameterWithNaN_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ParameterWithNaN_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ParameterWithNaN_Test_vtable {
        destroy: ConstantFoldingReducerTest_ParameterWithNaN_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ParameterWithNaN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ParameterWithNaN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ParameterWithNaN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ParameterWithNaN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for nan in rt::values_in(ConstantFoldingReducerTest_ParameterWithNaN_Test_TestBody_kNaNs.p()) {
            let mut nan_done = false;
            while !nan_done {
                {
                    rt::local!(gtest_trace_134, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_134,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            134,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"nan".as_ptr() as *const [i8; 4],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                nan,
                            ),
                        );
                    }
                    let _gtest_trace_134 = rt::guard(gtest_trace_134);
                    while !nan_done {
                        let node = GraphTest::Parameter_Type(
                            this as *mut GraphTest,
                            Type::Constant(
                                nan,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, string);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        138,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_5.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                let mut t_9 = rt::room!(IsNaNMatcher);
                                rt::temp!(t_8, Matcher<f64, f64>);
                                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsNumberConstant(t_7.p(), {
                                        internal_MatcherBaseImpl_cad89::<IsNaNMatcher>::to_Matcher_f64_f64(
                                            t_8.p(),
                                            *({
                                                t_9 = IsNaN();
                                                &raw mut t_9
                                            }
                                                as *const internal_MatcherBaseImpl_cad89<IsNaNMatcher>),
                                        );
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
                            }
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_10, Message);
                                    rt::temp!(t_12, AssertHelper);
                                    Message::ctor(t_10.p());
                                    let a_11 = t_10.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_12.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        139,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
                                }
                            }
                        }
                        nan_done = true;
                    }
                }
            }
        }
        let node = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Constant(
                HeapNumber::value(
                    ReadOnlyRoots::new_Isolate_ptr(
                        TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const TestWithNativeContext,
                        ),
                    )
                    .nan_value()
                    .base
                    .op_arrow(),
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_20 = rt::room!(IsNaNMatcher);
                rt::temp!(t_19, Matcher<f64, f64>);
                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_17, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_17.p(), {
                    IsNumberConstant(t_18.p(), {
                        internal_MatcherBaseImpl_cad89::<IsNaNMatcher>::to_Matcher_f64_f64(
                            t_19.p(),
                            *({
                                t_20 = IsNaN();
                                &raw mut t_20
                            } as *const internal_MatcherBaseImpl_cad89<IsNaNMatcher>),
                        );
                        t_19.live()
                    });
                    t_18.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_17.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        let node = GraphTest::Parameter_Type(this as *mut GraphTest, Type::NaN(), 0);
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_31 = rt::room!(IsNaNMatcher);
                rt::temp!(t_30, Matcher<f64, f64>);
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_28.p(), {
                    IsNumberConstant(t_29.p(), {
                        internal_MatcherBaseImpl_cad89::<IsNaNMatcher>::to_Matcher_f64_f64(
                            t_30.p(),
                            *({
                                t_31 = IsNaN();
                                &raw mut t_31
                            } as *const internal_MatcherBaseImpl_cad89<IsNaNMatcher>),
                        );
                        t_30.live()
                    });
                    t_29.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_28.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ParameterWithNaN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ParameterWithNaN_Test_test_info_() {
    *ConstantFoldingReducerTest_ParameterWithNaN_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7139);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterWithNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                130,
            ),
            unique_ptr_7139::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ParameterWithNaN_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ParameterWithNaN_Test>::internal_new_f8890(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ParameterWithNaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

pub static ConstantFoldingReducerTest_ParameterWithNaN_Test_TestBody_kNaNs: rt::Const<[f64; 3]> =
    rt::Const::new([f64::from_bits(0xFFF8000000000000), f64::NAN, f64::from_bits(0x7FF4000000000000)]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithPlainNumber_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test),
    pub Setup: unsafe fn(
        *mut ConstantFoldingReducerTest_ParameterWithPlainNumber_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_vtable {
        destroy: ConstantFoldingReducerTest_ParameterWithPlainNumber_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ParameterWithPlainNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ParameterWithPlainNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ParameterWithPlainNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for value in rt::values_in(kFloat64Values.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_159, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_159,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            159,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"value".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_159 = rt::guard(gtest_trace_159);
                    while !value_done {
                        let node = GraphTest::Parameter_Type(
                            this as *mut GraphTest,
                            Type::Constant(
                                value,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, string);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        163,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_5.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_8, Matcher<f64, f64>);
                                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsNumberConstant(t_7.p(), {
                                        Matcher::<f64, f64>::ctor_f64(t_8.p(), value);
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
                            }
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
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        164,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for value in rt::values_in(kIntegerValues.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace_166, ScopedTrace);
                    {
                        rt::temp!(t_12, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_166,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            166,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_12.p());
                                            t_12.live()
                                        },
                                        c"value".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace_166 = rt::guard(gtest_trace_166);
                    while !value_done {
                        let node = GraphTest::Parameter_Type(
                            this as *mut GraphTest,
                            Type::Range_f64(
                                value,
                                value,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_13, Message);
                                    rt::temp!(t_16, string);
                                    rt::temp!(t_15, AssertHelper);
                                    Message::ctor(t_13.p());
                                    let a_14 = t_13.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_15.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        170,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_16.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_16.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_19, Matcher<f64, f64>);
                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                rt::temp!(t_17, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_17.p(), {
                                    IsNumberConstant(t_18.p(), {
                                        Matcher::<f64, f64>::ctor_f64(t_19.p(), value);
                                        t_19.live()
                                    });
                                    t_18.live()
                                });
                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_17.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
                            }
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_20, Message);
                                    rt::temp!(t_22, AssertHelper);
                                    Message::ctor(t_20.p());
                                    let a_21 = t_20.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_22.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        171,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_22.live(), a_21);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_test_info_() {
    *ConstantFoldingReducerTest_ParameterWithPlainNumber_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a81e);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterWithPlainNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_a81e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ParameterWithPlainNumber_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ParameterWithPlainNumber_Test>::internal_new_c1747(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ParameterWithPlainNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithUndefined_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ParameterWithUndefined_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithUndefined_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithUndefined_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithUndefined_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithUndefined_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ParameterWithUndefined_Test),
    pub Setup: unsafe fn(
        *mut ConstantFoldingReducerTest_ParameterWithUndefined_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ParameterWithUndefined_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ParameterWithUndefined_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ParameterWithUndefined_Test_vtable {
        destroy: ConstantFoldingReducerTest_ParameterWithUndefined_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ParameterWithUndefined_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ParameterWithUndefined_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ParameterWithUndefined_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ParameterWithUndefined_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let undefined =
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                TestWithNativeContext::factory::<WithDefaultPlatformMixin<Test>>(this as *const TestWithNativeContext)
                    as *mut FactoryBase<Factory>,
            ));
        let node = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Undefined(), 0);
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        181,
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
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsUndefinedConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let node = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
                GraphTest::broker(this as *mut GraphTest),
                Handle::<Object>::new_T_172::<HeapObject>(undefined),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    GraphTest::IsUndefinedConstant(t_15.p(), this as *mut GraphTest);
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ParameterWithUndefined_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ParameterWithUndefined_Test_test_info_() {
    *ConstantFoldingReducerTest_ParameterWithUndefined_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b74);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterWithUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_1b74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ParameterWithUndefined_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ParameterWithUndefined_Test>::internal_new_b65d9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ParameterWithUndefined_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithFalsish_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test),
    pub Setup:
        unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithFalsish_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_vtable {
        destroy: ConstantFoldingReducerTest_ToBooleanWithFalsish_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ToBooleanWithFalsish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ToBooleanWithFalsish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ToBooleanWithFalsish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ToBoolean
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Union(
                Type::MinusZero(),
                Type::Union(
                    Type::NaN(),
                    Type::Union(
                        Type::Null(),
                        Type::Union(
                            Type::Undefined(),
                            Type::Union(
                                Type::Undetectable(),
                                Type::Union(
                                    Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                                        GraphTest::broker(this as *mut GraphTest),
                                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest)).base,
                                        WithZoneMixin::<TestWithNativeContext>::zone(
                                            this as *mut WithZoneMixin<TestWithNativeContext>,
                                        ),
                                    ),
                                    Type::Range_f64(
                                        0.0,
                                        0.0,
                                        WithZoneMixin::<TestWithNativeContext>::zone(
                                            this as *mut WithZoneMixin<TestWithNativeContext>,
                                        ),
                                    ),
                                    WithZoneMixin::<TestWithNativeContext>::zone(
                                        this as *mut WithZoneMixin<TestWithNativeContext>,
                                    ),
                                ),
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            ),
                            WithZoneMixin::<TestWithNativeContext>::zone(
                                this as *mut WithZoneMixin<TestWithNativeContext>,
                            ),
                        ),
                        WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                    ),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::ToBoolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        221,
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
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsFalseConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_test_info_() {
    *ConstantFoldingReducerTest_ToBooleanWithFalsish_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac22);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithFalsish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                196,
            ),
            unique_ptr_ac22::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ToBooleanWithFalsish_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ToBooleanWithFalsish_Test>::internal_new_2778f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ToBooleanWithFalsish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithTruish_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithTruish_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test),
    pub Setup:
        unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithTruish_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ToBooleanWithTruish_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ToBooleanWithTruish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ToBooleanWithTruish_Test_vtable {
        destroy: ConstantFoldingReducerTest_ToBooleanWithTruish_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ToBooleanWithTruish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ToBooleanWithTruish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ToBooleanWithTruish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ToBooleanWithTruish_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Union(
                Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
                    GraphTest::broker(this as *mut GraphTest),
                    JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest)).base,
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                ),
                Type::Union(
                    Type::DetectableReceiver(),
                    Type::Symbol(),
                    WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
                ),
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::ToBoolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        235,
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
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsTrueConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ToBooleanWithTruish_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ToBooleanWithTruish_Test_test_info_() {
    *ConstantFoldingReducerTest_ToBooleanWithTruish_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57f0);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithTruish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_57f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantFoldingReducerTest_ToBooleanWithTruish_Test>>(
                    TestFactoryImpl::<ConstantFoldingReducerTest_ToBooleanWithTruish_Test>::internal_new_67550(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ToBooleanWithTruish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test {
    pub base: ConstantFoldingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test),
    pub SetUp: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test),
    pub TearDown: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test),
    pub TestBody: unsafe fn(*mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test),
    pub Setup: unsafe fn(
        *mut ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_vtable {
        destroy: ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test::dtor,
        delete: |p0| unsafe {
            ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantFoldingReducerTest::ctor(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = GraphTest::Parameter_Type(
            this as *mut GraphTest,
            Type::Range_f64(
                1.0,
                f64::INFINITY,
                WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            ),
            0,
        );
        let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::ToBoolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::UseValue(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::Reduce(this as *mut ConstantFoldingReducerTest, node);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size_: 66,
                            _of: std::marker::PhantomData,
                        },
                        244,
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
                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsTrueConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"use_value->InputAt(1)".as_ptr(), &Node::InputAt(use_value, 1));
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_test_info_() {
    *ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5406);
        string::ctor_0(t_1.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToBooleanWithNonZeroPlainNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_ConstantFoldingReducerTest(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_5406::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test>,
                >(TestFactoryImpl::<
                    ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test,
                >::internal_new_d3d62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTest_ToBooleanWithNonZeroPlainNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantFoldingReducerTest::dtor(this as *mut ConstantFoldingReducerTest); }
}
