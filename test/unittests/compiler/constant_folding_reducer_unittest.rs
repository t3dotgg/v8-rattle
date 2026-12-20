// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/constant-folding-reducer-unittest.cc

use crate::lib::memory::{
    UniquePtrConstantFoldingReducerTestParameterWithMinusZeroTest,
    UniquePtrConstantFoldingReducerTestParameterWithNaNTest, UniquePtrConstantFoldingReducerTestParameterWithNullTest,
    UniquePtrConstantFoldingReducerTestParameterWithPlainNumberTest,
    UniquePtrConstantFoldingReducerTestParameterWithUndefinedTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithFalsishTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithTruishTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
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
use crate::test_::unittests::compiler::node_test_utils::{is_heap_constant, is_number_constant};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_constant_folding_reducer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::testing::gmock_support::{IsNaNMatcher, is_nan};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImpl_2, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub static FLOAT64_VALUES: rt::Const<[f64; 100]> = rt::Const::new([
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

pub static INTEGER_VALUES: rt::Const<[f64; 12]> = rt::Const::new([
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
    pub simplified: SimplifiedOperatorBuilder,
    pub deps: CompilationDependencies,
}

impl ConstantFoldingReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        CompilationDependencies::construct(
            &raw mut (*this).deps,
            GraphTest::broker(this as *mut GraphTest),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        CompilationDependencies::destroy(&raw mut (*this).deps);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            javascript = JSOperatorBuilder::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        rt::object!(
            jsgraph = JSGraph::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                javascript,
                Self::simplified(this),
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::object!(
            reducer = ConstantFoldingReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                GraphTest::broker(this as *mut GraphTest)
            )
        );
        ConstantFoldingReducer::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn use_value(this: *mut Self, node: *mut Node) -> *mut Node {
        let start = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::start(GraphTest::common(this as *mut GraphTest), 1),
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::number_constant(GraphTest::common(this as *mut GraphTest), 0.0),
        );
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            node,
            start,
            start,
        )
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTest),
    pub setup: unsafe fn(*mut ConstantFoldingReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<ConstantFoldingReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstantFoldingReducerTestVtable {
            destroy: ConstantFoldingReducerTest::destroy,
            delete: |p0| unsafe {
                ConstantFoldingReducerTest::destroy(p0);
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
pub struct ConstantFoldingReducerTestParameterWithMinusZeroTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestParameterWithMinusZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let node = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::constant(
                -0.0,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_constant(t_2.p(), {
                        <Matcher<f64>>::construct_from_value(t.p(), -0.0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_3.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node = GraphTest::parameter_type(this as *mut GraphTest, Type::minus_zero(), 0);
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<f64>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_constant(t_2.p(), {
                        <Matcher<f64>>::construct_from_value(t.p(), -0.0);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_3.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::union_(
                Type::minus_zero(),
                Type::constant(
                    0.0,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                ),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestParameterWithMinusZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterWithMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrConstantFoldingReducerTestParameterWithMinusZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestParameterWithMinusZeroTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestParameterWithMinusZeroTest>::new_constant_folding_reducer_test_parameter_with_minus_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestParameterWithMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_MINUS_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest),
    pub setup:
        unsafe fn(*mut ConstantFoldingReducerTestParameterWithMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestParameterWithMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithMinusZeroTestVtable {
        destroy: ConstantFoldingReducerTestParameterWithMinusZeroTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestParameterWithMinusZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestParameterWithMinusZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithNullTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestParameterWithNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let null = Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                as *mut FactoryBase<Factory>,
        ));
        let node = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::constant_js_heap_broker(
                GraphTest::broker(this as *mut GraphTest),
                Handle::<Object>::from_handle::<HeapObject>(null),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_heap_constant(t.p(), null);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node = GraphTest::parameter_type(this as *mut GraphTest, Type::null(), 0);
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_heap_constant(t.p(), null);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_null_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestParameterWithNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterWithNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrConstantFoldingReducerTestParameterWithNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestParameterWithNullTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestParameterWithNullTest>::new_constant_folding_reducer_test_parameter_with_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestParameterWithNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithNullTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest),
    pub setup: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestParameterWithNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithNullTestVtable {
        destroy: ConstantFoldingReducerTestParameterWithNullTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestParameterWithNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestParameterWithNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithNaNTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestParameterWithNaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        for nan in rt::values_in(TEST_BODY_NANS.p()) {
            let mut nan_done = false;
            while !nan_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            134,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"nan\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                nan,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !nan_done {
                        let node = GraphTest::parameter_type(
                            this as *mut GraphTest,
                            Type::constant(
                                nan,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                                            __data:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        138,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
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
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                let mut t = rt::room!(IsNaNMatcher);
                                rt::temp!(t_2, Matcher<f64>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_number_constant(t_3.p(), {
                                        MatcherBaseImpl_2::<IsNaNMatcher>::to_f64_matcher_2(
                                            t_2.p(),
                                            *({
                                                t = is_nan();
                                                &raw mut t
                                            }
                                                as *const MatcherBaseImpl_2<IsNaNMatcher>),
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar,
                                    t_4.live(),
                                    c"use_value->InputAt(1)".as_ptr(),
                                    &Node::input_at(use_value, 1),
                                );
                            }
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
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        139,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        nan_done = true;
                    }
                }
            }
        }
        let node = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::constant(
                HeapNumber::value(
                    ReadOnlyRoots::from_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ))
                    .nan_value()
                    .base
                    .arrow(),
                ),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(IsNaNMatcher);
                rt::temp!(t_2, Matcher<f64>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_constant(t_3.p(), {
                        MatcherBaseImpl_2::<IsNaNMatcher>::to_f64_matcher_2(
                            t_2.p(),
                            *({
                                t = is_nan();
                                &raw mut t
                            } as *const MatcherBaseImpl_2<IsNaNMatcher>),
                        );
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_4.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node = GraphTest::parameter_type(this as *mut GraphTest, Type::nan(), 0);
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(IsNaNMatcher);
                rt::temp!(t_2, Matcher<f64>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_number_constant(t_3.p(), {
                        MatcherBaseImpl_2::<IsNaNMatcher>::to_f64_matcher_2(
                            t_2.p(),
                            *({
                                t = is_nan();
                                &raw mut t
                            } as *const MatcherBaseImpl_2<IsNaNMatcher>),
                        );
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_4.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_nan_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestParameterWithNaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterWithNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrConstantFoldingReducerTestParameterWithNaNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestParameterWithNaNTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestParameterWithNaNTest>::new_constant_folding_reducer_test_parameter_with_nan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_NANS: rt::Const<[f64; 3]> =
    rt::Const::new([f64::from_bits(0xFFF8000000000000), f64::NAN, f64::from_bits(0x7FF4000000000000)]);

impl ConstantFoldingReducerTestParameterWithNaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithNaNTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest),
    pub setup: unsafe fn(*mut ConstantFoldingReducerTestParameterWithNaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestParameterWithNaNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithNaNTestVtable {
        destroy: ConstantFoldingReducerTestParameterWithNaNTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestParameterWithNaNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestParameterWithNaNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithPlainNumberTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestParameterWithPlainNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        for value in rt::values_in(FLOAT64_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            159,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        let node = GraphTest::parameter_type(
                            this as *mut GraphTest,
                            Type::constant(
                                value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                                            __data:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        163,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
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
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t, Matcher<f64>);
                                rt::temp!(t_2, Matcher<*mut Node>);
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(t.p(), value);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar,
                                    t_3.live(),
                                    c"use_value->InputAt(1)".as_ptr(),
                                    &Node::input_at(use_value, 1),
                                );
                            }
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
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        164,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        value_done = true;
                    }
                }
            }
        }
        for value in rt::values_in(INTEGER_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            166,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"value\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                value,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !value_done {
                        let node = GraphTest::parameter_type(
                            this as *mut GraphTest,
                            Type::range_f64(
                                value,
                                value,
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            ),
                            0,
                        );
                        let use_value =
                            ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
                        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                                            __data:
                                                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 66,
                                            _of: std::marker::PhantomData,
                                        },
                                        170,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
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
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t, Matcher<f64>);
                                rt::temp!(t_2, Matcher<*mut Node>);
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_number_constant(t_2.p(), {
                                        <Matcher<f64>>::construct_from_value(t.p(), value);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar,
                                    t_3.live(),
                                    c"use_value->InputAt(1)".as_ptr(),
                                    &Node::input_at(use_value, 1),
                                );
                            }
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
                                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                                        171,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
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

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_plain_number_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestParameterWithPlainNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterWithPlainNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrConstantFoldingReducerTestParameterWithPlainNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestParameterWithPlainNumberTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestParameterWithPlainNumberTest>::new_constant_folding_reducer_test_parameter_with_plain_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestParameterWithPlainNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithPlainNumberTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest),
    pub setup:
        unsafe fn(*mut ConstantFoldingReducerTestParameterWithPlainNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestParameterWithPlainNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithPlainNumberTestVtable {
        destroy: ConstantFoldingReducerTestParameterWithPlainNumberTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestParameterWithPlainNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestParameterWithPlainNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithUndefinedTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestParameterWithUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let undefined = Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                as *mut FactoryBase<Factory>,
        ));
        let node = GraphTest::parameter_type(this as *mut GraphTest, Type::undefined(), 0);
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    GraphTest::is_undefined_constant(t.p(), this as *mut GraphTest);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::constant_js_heap_broker(
                GraphTest::broker(this as *mut GraphTest),
                Handle::<Object>::from_handle::<HeapObject>(undefined),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    GraphTest::is_undefined_constant(t.p(), this as *mut GraphTest);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_undefined_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestParameterWithUndefinedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterWithUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrConstantFoldingReducerTestParameterWithUndefinedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestParameterWithUndefinedTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestParameterWithUndefinedTest>::new_constant_folding_reducer_test_parameter_with_undefined_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestParameterWithUndefinedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestParameterWithUndefinedTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest),
    pub setup:
        unsafe fn(*mut ConstantFoldingReducerTestParameterWithUndefinedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestParameterWithUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithUndefinedTestVtable {
        destroy: ConstantFoldingReducerTestParameterWithUndefinedTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestParameterWithUndefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestParameterWithUndefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithFalsishTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestToBooleanWithFalsishTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::union_(
                Type::minus_zero(),
                Type::union_(
                    Type::nan(),
                    Type::union_(
                        Type::null(),
                        Type::union_(
                            Type::undefined(),
                            Type::union_(
                                Type::undetectable(),
                                Type::union_(
                                    Type::constant_js_heap_broker_object_ref(
                                        GraphTest::broker(this as *mut GraphTest),
                                        JSHeapBroker::false_value(GraphTest::broker(this as *mut GraphTest)).base,
                                        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                        ),
                                    ),
                                    Type::range_f64(
                                        0.0,
                                        0.0,
                                        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                        ),
                                    ),
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                    ),
                                ),
                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                ),
                            ),
                            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ),
                        ),
                        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                        ),
                    ),
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                ),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let node = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::to_boolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    GraphTest::is_false_constant(t.p(), this as *mut GraphTest);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_falsish_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestToBooleanWithFalsishTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToBooleanWithFalsish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                196,
            ),
            UniquePtrConstantFoldingReducerTestToBooleanWithFalsishTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestToBooleanWithFalsishTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestToBooleanWithFalsishTest>::new_constant_folding_reducer_test_to_boolean_with_falsish_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestToBooleanWithFalsishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ToBoolean
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithFalsishTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest),
    pub setup: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithFalsishTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestToBooleanWithFalsishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithFalsishTestVtable {
        destroy: ConstantFoldingReducerTestToBooleanWithFalsishTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestToBooleanWithFalsishTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestToBooleanWithFalsishTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithTruishTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestToBooleanWithTruishTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::union_(
                Type::constant_js_heap_broker_object_ref(
                    GraphTest::broker(this as *mut GraphTest),
                    JSHeapBroker::true_value(GraphTest::broker(this as *mut GraphTest)).base,
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                ),
                Type::union_(
                    Type::detectable_receiver(),
                    Type::symbol(),
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ),
                ),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let node = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::to_boolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    GraphTest::is_true_constant(t.p(), this as *mut GraphTest);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_truish_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestToBooleanWithTruishTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToBooleanWithTruish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrConstantFoldingReducerTestToBooleanWithTruishTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestToBooleanWithTruishTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestToBooleanWithTruishTest>::new_constant_folding_reducer_test_to_boolean_with_truish_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestToBooleanWithTruishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithTruishTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest),
    pub setup: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithTruishTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestToBooleanWithTruishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithTruishTestVtable {
        destroy: ConstantFoldingReducerTestToBooleanWithTruishTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestToBooleanWithTruishTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestToBooleanWithTruishTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    pub base: ConstantFoldingReducerTest,
}

impl ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(
            this as *mut GraphTest,
            Type::range_f64(
                1.0,
                f64::INFINITY,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                ),
            ),
            0,
        );
        let node = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::to_boolean(ConstantFoldingReducerTest::simplified(
                this as *mut ConstantFoldingReducerTest,
            )),
            input,
        );
        let use_value = ConstantFoldingReducerTest::use_value(this as *mut ConstantFoldingReducerTest, node);
        let r = ConstantFoldingReducerTest::reduce(this as *mut ConstantFoldingReducerTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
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
                            __data: c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                            __size: 66,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    GraphTest::is_true_constant(t.p(), this as *mut GraphTest);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar, t_2.live(), c"use_value->InputAt(1)".as_ptr(), &Node::input_at(use_value, 1)
                );
            }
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
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_non_zero_plain_number_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantFoldingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToBooleanWithNonZeroPlainNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_constant_folding_reducer_test(),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest>>(TestFactoryImplVtable::<ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest>::new_constant_folding_reducer_test_to_boolean_with_non_zero_plain_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantFoldingReducerTest::construct(this as *mut ConstantFoldingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConstantFoldingReducerTest::destroy(this as *mut ConstantFoldingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTestVtable {
    pub destroy: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest),
    pub delete: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest),
    pub set_up: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest),
    pub tear_down: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest),
    pub test_body: unsafe fn(*mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest),
    pub setup: unsafe fn(
        *mut ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTestVtable {
        destroy: ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest::destroy,
        delete: |p0| unsafe {
            ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
