// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/typed-optimization-unittest.cc

use crate::lib::memory::{
    UniquePtrTypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
    UniquePtrTypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
    UniquePtrTypedOptimizationTestToBooleanWithAnyTest, UniquePtrTypedOptimizationTestToBooleanWithBooleanTest,
    UniquePtrTypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
    UniquePtrTypedOptimizationTestToBooleanWithNumberTest,
    UniquePtrTypedOptimizationTestToBooleanWithOrderedNumberTest,
    UniquePtrTypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest,
    UniquePtrTypedOptimizationTestToBooleanWithStringTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::InternalizedString;
use crate::test_::unittests::compiler::graph_unittest::{GraphTest, TypedGraphTest};
use crate::test_::unittests::compiler::node_test_utils::{
    is_boolean_not, is_heap_constant, is_number_constant, is_number_equal, is_number_to_boolean,
    is_object_is_undetectable, is_reference_equal,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_typed_optimization_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplMatcher, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTest {
    pub base: TypedGraphTest,
    pub simplified: SimplifiedOperatorBuilder,
    pub deps: CompilationDependencies,
}

impl TypedOptimizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedGraphTest::construct(this as *mut TypedGraphTest, 3);
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_VTABLE);
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        CompilationDependencies::construct(
            &raw mut (*this).deps,
            GraphTest::broker(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_VTABLE);
        CompilationDependencies::destroy(&raw mut (*this).deps);
        TypedGraphTest::destroy(this as *mut TypedGraphTest);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            javascript = JSOperatorBuilder::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                javascript,
                Self::simplified(this),
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::object!(
            reducer = TypedOptimization::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                &raw mut (*this).deps,
                jsgraph,
                GraphTest::broker(this as *mut GraphTest)
            )
        );
        TypedOptimization::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTest),
    pub delete: unsafe fn(*mut TypedOptimizationTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTest),
    pub setup: unsafe fn(*mut TypedOptimizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_VTABLE: rt::Const<(rt::VTable<TypedOptimizationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedOptimizationTestVtable {
            destroy: TypedOptimizationTest::destroy,
            delete: |p0| unsafe {
                TypedOptimizationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithBooleanTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithBooleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        53,
                        string::to_string_view({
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
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"input".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const input,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToBooleanWithBoolean".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 50)).0, get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 50), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 50), UniquePtrTypedOptimizationTestToBooleanWithBooleanTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TypedOptimizationTestToBooleanWithBooleanTest>, UniquePtrTypedOptimizationTestToBooleanWithBooleanTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithBooleanTest>::new_typed_optimization_test_to_boolean_with_boolean_test())).0) as *mut TestFactoryBase)
    };
}

impl TypedOptimizationTestToBooleanWithBooleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_BOOLEAN_TEST_VTABLE);
        // -----------------------------------------------------------------------------
        // ToBoolean
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithBooleanTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithBooleanTestVtable {
        destroy: TypedOptimizationTestToBooleanWithBooleanTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithBooleanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithBooleanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithOrderedNumberTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithOrderedNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::ordered_number(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        60,
                        string::to_string_view({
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
                rt::temp!(t_2, Matcher<f64>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_boolean_not(t_6.p(), {
                        is_number_equal(
                            t_4.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                                t.live()
                            },
                            {
                                is_number_constant(t_3.p(), {
                                    <Matcher<f64>>::construct_from_value(t_2.p(), 0.0);
                                    t_2.live()
                                });
                                t_3.live()
                            },
                        );
                        t_4.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_ordered_number_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ToBooleanWithOrderedNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                57,
            ))
            .0,
            get_type_id_typed_optimization_test(),
            SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrTypedOptimizationTestToBooleanWithOrderedNumberTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TypedOptimizationTestToBooleanWithOrderedNumberTest>,
                    UniquePtrTypedOptimizationTestToBooleanWithOrderedNumberTest,
                >(TestFactoryImpl::<
                    TypedOptimizationTestToBooleanWithOrderedNumberTest,
                >::new_typed_optimization_test_to_boolean_with_ordered_number_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTestToBooleanWithOrderedNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithOrderedNumberTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest),
    pub setup:
        unsafe fn(*mut TypedOptimizationTestToBooleanWithOrderedNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ORDERED_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithOrderedNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithOrderedNumberTestVtable {
        destroy: TypedOptimizationTestToBooleanWithOrderedNumberTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithOrderedNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithOrderedNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithNumberTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::number(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        68,
                        string::to_string_view({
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_number_to_boolean(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_number_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToBooleanWithNumber".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 65)).0, get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 65), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 65), UniquePtrTypedOptimizationTestToBooleanWithNumberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TypedOptimizationTestToBooleanWithNumberTest>, UniquePtrTypedOptimizationTestToBooleanWithNumberTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithNumberTest>::new_typed_optimization_test_to_boolean_with_number_test())).0) as *mut TestFactoryBase)
    };
}

impl TypedOptimizationTestToBooleanWithNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithNumberTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithNumberTestVtable {
        destroy: TypedOptimizationTestToBooleanWithNumberTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::detectable_receiver_or_null(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        75,
                        string::to_string_view({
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_boolean_not(t_4.p(), {
                        is_reference_equal(
                            t_3.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                                t.live()
                            },
                            {
                                GraphTest::is_null_constant(t_2.p(), this as *mut GraphTest);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    });
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_detectable_receiver_or_null_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ToBooleanWithDetectableReceiverOrNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                72,
            ))
            .0,
            get_type_id_typed_optimization_test(),
            SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrTypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest>,
                        UniquePtrTypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
                    >(TestFactoryImpl::<
                        TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
                    >::new_typed_optimization_test_to_boolean_with_detectable_receiver_or_null_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_DETECTABLE_RECEIVER_OR_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTestVtable {
        destroy: TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithDetectableReceiverOrNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::receiver_or_null_or_undefined(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        83,
                        string::to_string_view({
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_boolean_not(t_3.p(), {
                        is_object_is_undetectable(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_receiver_or_null_or_undefined_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToBooleanWithReceiverOrNullOrUndefined".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 80)).0, get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 80), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 80), UniquePtrTypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest>, UniquePtrTypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest>::new_typed_optimization_test_to_boolean_with_receiver_or_null_or_undefined_test())).0) as *mut TestFactoryBase)
    };
}

impl TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTestVtable {
        destroy: TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithReceiverOrNullOrUndefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithStringTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::string(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        90,
                        string::to_string_view({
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_boolean_not(t_4.p(), {
                        is_reference_equal(
                            t_3.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), input);
                                t.live()
                            },
                            {
                                is_heap_constant(
                                    t_2.p(),
                                    Handle::<HeapObject>::from_handle::<InternalizedString>(
                                        FactoryBase::<Factory>::empty_string(TestWithNativeContext::factory(
                                            this as *const TestWithNativeContext,
                                        )
                                            as *mut FactoryBase<Factory>),
                                    ),
                                );
                                t_2.live()
                            },
                        );
                        t_3.live()
                    });
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_string_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToBooleanWithString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 87)).0, get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 87), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 87), UniquePtrTypedOptimizationTestToBooleanWithStringTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TypedOptimizationTestToBooleanWithStringTest>, UniquePtrTypedOptimizationTestToBooleanWithStringTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithStringTest>::new_typed_optimization_test_to_boolean_with_string_test())).0) as *mut TestFactoryBase)
    };
}

impl TypedOptimizationTestToBooleanWithStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithStringTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithStringTestVtable {
        destroy: TypedOptimizationTestToBooleanWithStringTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithAnyTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestToBooleanWithAnyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::to_boolean(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                input,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        99,
                        string::to_string_view({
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
                return;
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_to_boolean_with_any_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToBooleanWithAny".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 96)).0, get_type_id_typed_optimization_test(), SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 96), SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(), 96), UniquePtrTypedOptimizationTestToBooleanWithAnyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TypedOptimizationTestToBooleanWithAnyTest>, UniquePtrTypedOptimizationTestToBooleanWithAnyTest>(TestFactoryImpl::<TypedOptimizationTestToBooleanWithAnyTest>::new_typed_optimization_test_to_boolean_with_any_test())).0) as *mut TestFactoryBase)
    };
}

impl TypedOptimizationTestToBooleanWithAnyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) = rt::table!(TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestToBooleanWithAnyTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest),
    pub setup: unsafe fn(*mut TypedOptimizationTestToBooleanWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_TO_BOOLEAN_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestToBooleanWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestToBooleanWithAnyTestVtable {
        destroy: TypedOptimizationTestToBooleanWithAnyTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestToBooleanWithAnyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestToBooleanWithAnyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// -----------------------------------------------------------------------------
/// reference_equal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let left = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 0);
        let right = GraphTest::true_constant(this as *mut GraphTest);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::reference_equal(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                left,
                right,
            ),
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/typed-optimization-unittest.cc"),
                        109,
                        string::to_string_view({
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
            PredicateFormatterFromMatcher::<*mut Node>::call_2::<*mut Node, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<*mut Node>(left),
                c"r.replacement()".as_ptr(),
                &r.replacement(),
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_reference_equal_with_boolean_true_constant_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ReferenceEqualWithBooleanTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                104,
            ))
            .0,
            get_type_id_typed_optimization_test(),
            SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrTypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest>,
                        UniquePtrTypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
                    >(TestFactoryImpl::<
                        TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
                    >::new_typed_optimization_test_reference_equal_with_boolean_true_constant_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_VTABLE);
        // -----------------------------------------------------------------------------
        // reference_equal
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTestVtable {
        destroy: TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestReferenceEqualWithBooleanTrueConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    pub base: TypedOptimizationTest,
}

impl TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let left = GraphTest::parameter_type(this as *mut GraphTest, Type::boolean(), 0);
        let right = GraphTest::false_constant(this as *mut GraphTest);
        let r = TypedOptimizationTest::reduce(
            this as *mut TypedOptimizationTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::reference_equal(TypedOptimizationTest::simplified(
                    this as *mut TypedOptimizationTest,
                )),
                left,
                right,
            ),
        );
        assert_true!(r.changed(), c"../../test/unittests/compiler/typed-optimization-unittest.cc");
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_boolean_not(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), left);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_optimization_test_reference_equal_with_boolean_false_constant_test_test_info() {
    *TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TypedOptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ReferenceEqualWithBooleanFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                113,
            ))
            .0,
            get_type_id_typed_optimization_test(),
            SuiteApiResolver::<TypedOptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TypedOptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/typed-optimization-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrTypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest>,
                        UniquePtrTypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
                    >(TestFactoryImpl::<
                        TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
                    >::new_typed_optimization_test_reference_equal_with_boolean_false_constant_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedOptimizationTest::construct(this as *mut TypedOptimizationTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedOptimizationTest::destroy(this as *mut TypedOptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub delete: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub set_up: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub tear_down: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub test_body: unsafe fn(*mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest),
    pub setup: unsafe fn(
        *mut TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_OPTIMIZATION_TEST_REFERENCE_EQUAL_WITH_BOOLEAN_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTestVtable {
        destroy: TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest::destroy,
        delete: |p0| unsafe {
            TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedOptimizationTestReferenceEqualWithBooleanFalseConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
