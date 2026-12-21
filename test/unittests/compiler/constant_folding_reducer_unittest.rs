// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/constant-folding-reducer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrConstantFoldingReducerTestParameterWithMinusZeroTest,
    UniquePtrConstantFoldingReducerTestParameterWithNaNTest, UniquePtrConstantFoldingReducerTestParameterWithNullTest,
    UniquePtrConstantFoldingReducerTestParameterWithPlainNumberTest,
    UniquePtrConstantFoldingReducerTestParameterWithUndefinedTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithFalsishTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest,
    UniquePtrConstantFoldingReducerTestToBooleanWithTruishTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_types::Type;
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_heap_constant, is_number_constant};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_constant_folding_reducer_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, expect_that_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_false_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(ConstantFoldingReducerTest, base: TypedGraphTest);

impl ConstantFoldingReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_VTABLE));
        self.simplified.construct(self.zone());
        self.deps.construct(self.broker(), self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_VTABLE));
        self.deps.destroy();
        TypedGraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(self),
                self.graph(),
                self.common(),
                javascript,
                self.simplified(),
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                self.broker(),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::object!(reducer = ConstantFoldingReducer::construct(graph_reducer.cast(), jsgraph, self.broker()));
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn use_value(&self, node: Ptr<Node>) -> Ptr<Node> {
        let start = self.graph().new_node_2(self.common().start(1));
        let zero = self.graph().new_node_2(self.common().number_constant(0.0));
        self.graph().new_node_with_4_nodes(self.common().return_(1), zero, node, start, start)
    }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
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
        type_info: ptr::null(),
        slots: ConstantFoldingReducerTestVtable {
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
pub struct ConstantFoldingReducerTestParameterWithMinusZeroTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestParameterWithMinusZeroTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestParameterWithMinusZeroTest {
    pub unsafe fn test_body(&self) {
        {
            let node = self.parameter_type(Type::constant(-0.0, self.zone()), 0);
            let use_value = self.use_value(node);
            let r = self.reduce(node);
            assert_true!(
                r.changed(),
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                c"r.Changed()",
                93
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(-0.0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        94,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let node = self.parameter_type(Type::minus_zero(), 0);
            let use_value = self.use_value(node);
            let r = self.reduce(node);
            assert_true!(
                r.changed(),
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                c"r.Changed()",
                100
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(-0.0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        101,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let node =
            self.parameter_type(Type::union_(Type::minus_zero(), Type::constant(0.0, self.zone()), self.zone()), 0);
        self.use_value(node);
        let r = self.reduce(node);
        expect_false_2!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            108
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterWithMinusZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 88), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestParameterWithMinusZeroTest>(TestFactoryImpl::<ConstantFoldingReducerTestParameterWithMinusZeroTest>::new_constant_folding_reducer_test_parameter_with_minus_zero_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestParameterWithMinusZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_MINUS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithMinusZeroTestVtable {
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
pub struct ConstantFoldingReducerTestParameterWithNullTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestParameterWithNullTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestParameterWithNullTest {
    pub unsafe fn test_body(&self) {
        let null = Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).null_value());
        {
            let node = self.parameter_type(
                Type::constant_js_heap_broker(self.broker(), Handle::from_handle(null), self.zone()),
                0,
            );
            let use_value = self.use_value(node);
            let r = self.reduce(node);
            assert_true!(
                r.changed(),
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                c"r.Changed()",
                118
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = is_heap_constant(null));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_2 = make_predicate_formatter_from_matcher(t)
                );
                t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        119,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let node = self.parameter_type(Type::null(), 0);
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            125
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = is_heap_constant(null));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                    126,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_null_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterWithNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 112), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestParameterWithNullTest>(TestFactoryImpl::<ConstantFoldingReducerTestParameterWithNullTest>::new_constant_folding_reducer_test_parameter_with_null_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestParameterWithNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithNullTestVtable {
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
pub struct ConstantFoldingReducerTestParameterWithNaNTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestParameterWithNaNTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestParameterWithNaNTest {
    pub unsafe fn test_body(&self) {
        for nan in rt::values_in(TEST_BODY_NANS.p()) {
            let mut nan_done = false;
            while !nan_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        134,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"nan\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(nan),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !nan_done {
                    {
                        let node = self.parameter_type(Type::constant(nan, self.zone()), 0);
                        let use_value = self.use_value(node);
                        let r = self.reduce(node);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                            c"r.Changed()",
                            138
                        );
                        expect_that_3!(Ptr::to(&mut use_value.input_at(1)), 139);
                    }
                    nan_done = true;
                }
            }
        }
        {
            let node = self.parameter_type(
                Type::constant(
                    ReadOnlyRoots::from_isolate(TestWithNativeContext::isolate(self)).nan_value().base.value(),
                    self.zone(),
                ),
                0,
            );
            let use_value = self.use_value(node);
            let r = self.reduce(node);
            assert_true!(
                r.changed(),
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                c"r.Changed()",
                146
            );
            expect_that_3!(Ptr::to(&mut use_value.input_at(1)), 147);
        }
        let node = self.parameter_type(Type::nan(), 0);
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            153
        );
        expect_that_3!(Ptr::to(&mut use_value.input_at(1)), 154);
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_nan_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterWithNaN".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 130), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestParameterWithNaNTest>(TestFactoryImpl::<ConstantFoldingReducerTestParameterWithNaNTest>::new_constant_folding_reducer_test_parameter_with_nan_test())).0).release().cast())
    };
}

pub static TEST_BODY_NANS: rt::Const<[f64; 3]> =
    rt::Const::new([f64::from_bits(0xFFF8000000000000), f64::NAN, f64::from_bits(0x7FF4000000000000)]);

impl ConstantFoldingReducerTestParameterWithNaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_NAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithNaNTestVtable {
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
pub struct ConstantFoldingReducerTestParameterWithPlainNumberTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestParameterWithPlainNumberTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestParameterWithPlainNumberTest {
    pub unsafe fn test_body(&self) {
        for value in rt::values_in(FLOAT64_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        159,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    {
                        let node = self.parameter_type(Type::constant(value, self.zone()), 0);
                        let use_value = self.use_value(node);
                        let r = self.reduce(node);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                            c"r.Changed()",
                            163
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(value));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                                    164,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    value_done = true;
                }
            }
        }
        for value in rt::values_in(INTEGER_VALUES.p()) {
            let mut value_done = false;
            while !value_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        166,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"value\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(value),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !value_done {
                    {
                        let node = self.parameter_type(Type::range_f64(value, value, self.zone()), 0);
                        let use_value = self.use_value(node);
                        let r = self.reduce(node);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                            c"r.Changed()",
                            170
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(value));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                                    171,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    value_done = true;
                }
            }
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_plain_number_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterWithPlainNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 158), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestParameterWithPlainNumberTest>(TestFactoryImpl::<ConstantFoldingReducerTestParameterWithPlainNumberTest>::new_constant_folding_reducer_test_parameter_with_plain_number_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestParameterWithPlainNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_PLAIN_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithPlainNumberTestVtable {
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
pub struct ConstantFoldingReducerTestParameterWithUndefinedTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestParameterWithUndefinedTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestParameterWithUndefinedTest {
    pub unsafe fn test_body(&self) {
        let undefined = Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).undefined_value());
        {
            let node = self.parameter_type(Type::undefined(), 0);
            let use_value = self.use_value(node);
            let r = self.reduce(node);
            assert_true!(
                r.changed(),
                c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
                c"r.Changed()",
                181
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = self.is_undefined_constant());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_2 = make_predicate_formatter_from_matcher(t)
                );
                t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let node = self.parameter_type(
            Type::constant_js_heap_broker(self.broker(), Handle::from_handle(undefined), self.zone()),
            0,
        );
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            188
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_undefined_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                    189,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_parameter_with_undefined_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterWithUndefined".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 175), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestParameterWithUndefinedTest>(TestFactoryImpl::<ConstantFoldingReducerTestParameterWithUndefinedTest>::new_constant_folding_reducer_test_parameter_with_undefined_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestParameterWithUndefinedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_PARAMETER_WITH_UNDEFINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestParameterWithUndefinedTestVtable {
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

// -----------------------------------------------------------------------------
// ToBoolean

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantFoldingReducerTestToBooleanWithFalsishTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestToBooleanWithFalsishTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestToBooleanWithFalsishTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(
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
                                        self.broker(),
                                        self.broker().false_value().base,
                                        self.zone(),
                                    ),
                                    Type::range_f64(0.0, 0.0, self.zone()),
                                    self.zone(),
                                ),
                                self.zone(),
                            ),
                            self.zone(),
                        ),
                        self.zone(),
                    ),
                    self.zone(),
                ),
                self.zone(),
            ),
            0,
        );
        let node = self.graph().new_node_with_node(self.simplified().to_boolean(), input);
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            221
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                    222,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_falsish_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithFalsish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 196)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 196), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestToBooleanWithFalsishTest>(TestFactoryImpl::<ConstantFoldingReducerTestToBooleanWithFalsishTest>::new_constant_folding_reducer_test_to_boolean_with_falsish_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestToBooleanWithFalsishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_FALSISH_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // ToBoolean
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithFalsishTestVtable {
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
pub struct ConstantFoldingReducerTestToBooleanWithTruishTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestToBooleanWithTruishTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestToBooleanWithTruishTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(
            Type::union_(
                Type::constant_js_heap_broker_object_ref(self.broker(), self.broker().true_value().base, self.zone()),
                Type::union_(Type::detectable_receiver(), Type::symbol(), self.zone()),
                self.zone(),
            ),
            0,
        );
        let node = self.graph().new_node_with_node(self.simplified().to_boolean(), input);
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            235
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                    236,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_truish_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithTruish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 225), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestToBooleanWithTruishTest>(TestFactoryImpl::<ConstantFoldingReducerTestToBooleanWithTruishTest>::new_constant_folding_reducer_test_to_boolean_with_truish_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestToBooleanWithTruishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_TRUISH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithTruishTestVtable {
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
pub struct ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    pub base: ConstantFoldingReducerTest,
}

rt::derives!(ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest, base: ConstantFoldingReducerTest);

impl ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::range_f64(1.0, f64::INFINITY, self.zone()), 0);
        let node = self.graph().new_node_with_node(self.simplified().to_boolean(), input);
        let use_value = self.use_value(node);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc",
            c"r.Changed()",
            244
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), Ptr::to(&mut use_value.input_at(1)));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(),
                    245,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_constant_folding_reducer_test_to_boolean_with_non_zero_plain_number_test_test_info() {
    *CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConstantFoldingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ToBooleanWithNonZeroPlainNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_type_id_constant_folding_reducer_test(), SuiteApiResolver::<ConstantFoldingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 239), SuiteApiResolver::<ConstantFoldingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest>(TestFactoryImpl::<ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest>::new_constant_folding_reducer_test_to_boolean_with_non_zero_plain_number_test())).0).release().cast())
    };
}

impl ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConstantFoldingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONSTANT_FOLDING_REDUCER_TEST_TO_BOOLEAN_WITH_NON_ZERO_PLAIN_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConstantFoldingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConstantFoldingReducerTestToBooleanWithNonZeroPlainNumberTestVtable {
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
