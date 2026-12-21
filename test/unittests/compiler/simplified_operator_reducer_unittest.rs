// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-reducer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest,
    UniquePtrSimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest,
    UniquePtrSimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest,
    UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test,
    UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest,
    UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest,
    UniquePtrSimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest,
    UniquePtrSimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest,
    UniquePtrSimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest,
    UniquePtrSimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest,
    UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest,
    UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest,
    UniquePtrSimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest,
    UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest,
    UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest,
    UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest,
    UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest,
    UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest,
    UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::simplified_operator_reducer::SimplifiedOperatorReducer;
use crate::src::handles::handles::Handle_2;
use crate::src::numbers::conversions::{double_to_int32, fast_i2_d, is_smi_double};
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_change_float64_to_int32, is_change_float64_to_uint32, is_change_int32_to_float64, is_change_uint32_to_float64,
    is_float64_constant, is_int32_constant, is_number_constant, is_truncate_float64_to_word32,
};
use crate::test_::unittests::copies::lib::tuple::TupleF64;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simplified_operator_reducer_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::testing::gmock_support::bit_eq;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, expect_that_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_4, assert_false,
    assert_false_2, assert_true, expect_eq_5, expect_false_2, expect_true_2,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest {
    pub base: GraphTest,
    pub simplified: SimplifiedOperatorBuilder,
}

rt::derives!(SimplifiedOperatorReducerTest, base: GraphTest);

impl SimplifiedOperatorReducerTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_VTABLE));
        self.simplified.construct(self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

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
        rt::object!(
            reducer =
                SimplifiedOperatorReducer::construct(graph_reducer.cast(), jsgraph, self.broker(), BranchSemantics::JS)
        );
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub setup: unsafe fn(*mut SimplifiedOperatorReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<SimplifiedOperatorReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestVtable {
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

pub static FLOAT64_VALUES: rt::Const<[f64; 100]> = rt::Const::new([
    f64::NEG_INFINITY,
    -6.52696e+290,
    -1.05768e+290,
    -5.34203e+268,
    -1.01997e+268,
    -8.22758e+266,
    -1.58402e+261,
    -5.15246e+241,
    -5.92107e+226,
    -1.21477e+226,
    -1.67913e+188,
    -1.6257e+184,
    -2.60043e+170,
    -2.52941e+168,
    -3.06033e+116,
    -4.56201e+52,
    -3.56788e+50,
    -9.9066e+38,
    -3.07261e+31,
    -2.1271e+09,
    -1.91489e+09,
    -1.73053e+09,
    -9.30675e+08,
    -2.603e04,
    -20453.0,
    -1.579e04,
    -11699.0,
    -111.0,
    -97.0,
    -78.0,
    -63.0,
    -58.0,
    -1.53858e-06,
    -2.98914e-12,
    -1.14741e-39,
    -8.20347e-57,
    -1.48932e-59,
    -3.17692e-66,
    -8.93103e-81,
    -3.91337e-83,
    -6.0489e-92,
    -8.83291e-113,
    -4.28266e-117,
    -1.92058e-178,
    -2.0567e-192,
    -1.68167e-194,
    -1.51841e-214,
    -3.98738e-234,
    -7.31851e-242,
    -2.21875e-253,
    -1.11612e-293,
    -0.0,
    0.0,
    2.22507e-308,
    1.06526e-307,
    4.16643e-227,
    6.76624e-223,
    2.0432e-197,
    3.16254e-184,
    1.37315e-173,
    2.88603e-172,
    1.54155e-99,
    4.42923e-81,
    1.40539e-73,
    5.4462e-73,
    1.24064e-58,
    3.11167e-58,
    2.75826e-39,
    0.143815,
    58.0,
    67.0,
    601.0,
    7941.0,
    11644.0,
    13697.0,
    2.568e04,
    29882.0,
    1.32165e+08,
    1.62439e+08,
    4.16837e+08,
    9.59097e+08,
    1.32491e+09,
    1.8728e+09,
    1.0672e+17,
    2.69606e+46,
    1.98285e+79,
    1.0098e+82,
    7.93064e+88,
    3.67444e+121,
    9.36506e+123,
    7.27954e+162,
    3.05316e+168,
    1.16171e+175,
    1.64771e+189,
    1.1622e+202,
    2.00748e+239,
    2.51778e+244,
    3.90282e+306,
    1.79769e+308,
    f64::INFINITY,
]);

pub static INT32_VALUES: rt::Const<[i32; 100]> = rt::Const::new([
    i32::MIN,
    -2104508227,
    -2103151830,
    -1435284490,
    -1378926425,
    -1318814539,
    -1289388009,
    -1287537572,
    -1279026536,
    -1241605942,
    -1226046939,
    -941837148,
    -779818051,
    -413830641,
    -245798087,
    -184657557,
    -127145950,
    -105483328,
    -32325,
    -26653,
    -23858,
    -23834,
    -22363,
    -19858,
    -19044,
    -18744,
    -15528,
    -5309,
    -3372,
    -2093,
    -104,
    -98,
    -97,
    -93,
    -84,
    -80,
    -78,
    -76,
    -72,
    -58,
    -57,
    -56,
    -55,
    -45,
    -40,
    -34,
    -32,
    -25,
    -24,
    -5,
    -2,
    0,
    3,
    10,
    24,
    34,
    42,
    46,
    47,
    48,
    52,
    56,
    64,
    65,
    71,
    76,
    79,
    81,
    82,
    97,
    102,
    103,
    104,
    106,
    107,
    109,
    116,
    122,
    3653,
    4485,
    12405,
    16504,
    26262,
    28704,
    29755,
    30554,
    16476817,
    605431957,
    832401070,
    873617242,
    914205764,
    1062628108,
    1087581664,
    1488498068,
    1534668023,
    1661587028,
    1696896187,
    1866841746,
    2032089723,
    i32::MAX,
]);

pub static NANS: rt::Const<[f64; 4]> = rt::Const::new([
    f64::from_bits(0xFFF8000000000000),
    f64::NAN,
    f64::from_bits(0x7FFFFFFFFFFFFFFF),
    f64::from_bits(0xFFFFFFFFFFFFFFFF),
]);

pub static CHECK_FOR_MINUS_ZERO_MODES: rt::Const<[CheckForMinusZeroMode; 2]> =
    rt::Const::new([CheckForMinusZeroMode::DontCheckForMinusZero, CheckForMinusZeroMode::CheckForMinusZero]);

// -----------------------------------------------------------------------------
// boolean_not

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().boolean_not(),
            self.graph().new_node_with_node(self.simplified().boolean_not(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            116
        );
        expect_eq_5!(
            param0.p(),
            Ptr::to(&mut reduction.replacement()),
            c"param0",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            117
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BooleanNotWithBooleanNot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 111), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest>::new_simplified_operator_reducer_test_boolean_not_with_boolean_not_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_BOOLEAN_NOT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // boolean_not
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest),
    pub setup:
        unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_BOOLEAN_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTestVtable {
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
pub struct SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction0 =
            self.reduce(self.graph().new_node_with_node(self.simplified().boolean_not(), self.false_constant()));
        assert_true!(
            reduction0.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction0.Changed()",
            124
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction0.replacement()".p(), Ptr::to(&mut reduction0.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    125,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_boolean_not_with_false_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BooleanNotWithFalseConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 121), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest>::new_simplified_operator_reducer_test_boolean_not_with_false_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction1 =
            self.reduce(self.graph().new_node_with_node(self.simplified().boolean_not(), self.true_constant()));
        assert_true!(
            reduction1.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction1.Changed()",
            132
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction1.replacement()".p(), Ptr::to(&mut reduction1.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    133,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_boolean_not_with_true_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BooleanNotWithTrueConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 129), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest>::new_simplified_operator_reducer_test_boolean_not_with_true_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTestVtable {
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
// change_tagged_to_bit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_bit_to_tagged(),
            self.graph().new_node_with_node(self.simplified().change_tagged_to_bit(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            145
        );
        expect_eq_5!(
            param0.p(),
            Ptr::to(&mut reduction.replacement()),
            c"param0",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            146
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_change_tagged_to_bit_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeBitToTaggedWithChangeTaggedToBit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 140)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 140), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_change_tagged_to_bit_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // change_tagged_to_bit
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction = self
            .reduce(self.graph().new_node_with_node(self.simplified().change_bit_to_tagged(), self.int32_constant(0)));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            152
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    153,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_zero_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeBitToTaggedWithZeroConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 149)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 149), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 149), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_zero_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction = self
            .reduce(self.graph().new_node_with_node(self.simplified().change_bit_to_tagged(), self.int32_constant(1)));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            159
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    160,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_one_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeBitToTaggedWithOneConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 156), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_one_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTestVtable {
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
// change_tagged_to_bit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction = self
            .reduce(self.graph().new_node_with_node(self.simplified().change_tagged_to_bit(), self.false_constant()));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            170
        );
        expect_that_3!(
            Ptr::to(&mut reduction.replacement()),
            0,
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            171
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_false_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToBitWithFalseConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 167), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_false_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // change_tagged_to_bit
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    pub unsafe fn test_body(&self) {
        let reduction = self
            .reduce(self.graph().new_node_with_node(self.simplified().change_tagged_to_bit(), self.true_constant()));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            177
        );
        expect_that_3!(
            Ptr::to(&mut reduction.replacement()),
            1,
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            178
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_true_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToBitWithTrueConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 174), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_true_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_tagged_to_bit(),
            self.graph().new_node_with_node(self.simplified().change_bit_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            186
        );
        expect_eq_5!(
            param0.p(),
            Ptr::to(&mut reduction.replacement()),
            c"param0",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            187
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToBitWithChangeBitToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 181), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_change_bit_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTestVtable {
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
// ChangeFloat64ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    pub unsafe fn test_body(&self) {
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        194,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    for n in rt::values_in(FLOAT64_VALUES.p()) {
                        let mut n_done = false;
                        while !n_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    195,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(n),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !n_done {
                                {
                                    let reduction = self.reduce(self.graph().new_node_with_node(
                                        self.simplified().change_float64_to_tagged(mode),
                                        self.float64_constant(n),
                                    ));
                                    assert_true!(
                                        reduction.changed(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"reduction.Changed()",
                                        198
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<f64>,
                                            t = bit_eq::<_, TupleF64>(n).to_matcher::<f64, f64, (), ()>()
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_3 = make_predicate_formatter_from_matcher(t_2)
                                        );
                                        t_3.call(
                                            gtest_ar.p(),
                                            c"reduction.replacement()".p(),
                                            Ptr::to(&mut reduction.replacement()),
                                        );
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 199, gtest_ar.failure_message()));
                                        t_2.assign(t);
                                    }
                                }
                                n_done = true;
                            }
                        }
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_float64_to_tagged_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeFloat64ToTaggedWithConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 193), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest>::new_simplified_operator_reducer_test_change_float64_to_tagged_with_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // ChangeFloat64ToTagged
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        207,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().change_float64_to_tagged(mode),
                            self.graph().new_node_with_node(self.simplified().change_tagged_to_float64(), param0),
                        ));
                        expect_false_2!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            211
                        );
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_float64_to_tagged_with_change_tagged_to_float64_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeFloat64ToTaggedWithChangeTaggedToFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 205), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test>::new_simplified_operator_reducer_test_change_float64_to_tagged_with_change_tagged_to_float64_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64TestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64TestVtable {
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
// ChangeInt32ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    pub unsafe fn test_body(&self) {
        for n in rt::values_in(INT32_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        220,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let reduction = self.reduce(
                            self.graph()
                                .new_node_with_node(self.simplified().change_int32_to_tagged(), self.int32_constant(n)),
                        );
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            223
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(
                                Matcher<f64>,
                                t = bit_eq::<_, TupleF64>(fast_i2_d(n)).to_matcher::<f64, f64, (), ()>()
                            );
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    224,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_int32_to_tagged_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeInt32ToTaggedWithConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 219), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest>::new_simplified_operator_reducer_test_change_int32_to_tagged_with_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // ChangeInt32ToTagged
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTestVtable {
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
// ChangeTaggedToFloat64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        236,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().change_tagged_to_float64(),
                            self.graph().new_node_with_node(self.simplified().change_float64_to_tagged(mode), param0),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            240
                        );
                        expect_eq_5!(
                            param0.p(),
                            Ptr::to(&mut reduction.replacement()),
                            c"param0",
                            c"reduction.replacement()",
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            241
                        );
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToFloat64WithChangeFloat64ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 234), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_float64_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // ChangeTaggedToFloat64
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_tagged_to_float64(),
            self.graph().new_node_with_node(self.simplified().change_int32_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            251
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(param0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_change_int32_to_float64(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    252,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_int32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToFloat64WithChangeInt32ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 246), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_int32_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_tagged_to_float64(),
            self.graph().new_node_with_node(self.simplified().change_uint32_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            262
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(param0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_change_uint32_to_float64(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    263,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_uint32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToFloat64WithChangeUint32ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 257), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_uint32_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    pub unsafe fn test_body(&self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        268,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let reduction =
                            self.reduce(self.graph().new_node_with_node(
                                self.simplified().change_tagged_to_float64(),
                                self.number_constant(n),
                            ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            271
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<f64>, t = bit_eq::<_, TupleF64>(n).to_matcher::<f64, f64, (), ()>());
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float64_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    272,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToFloat64WithConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 267), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    pub unsafe fn test_body(&self) {
        for nan in rt::values_in(NANS.p()) {
            let mut nan_done = false;
            while !nan_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        278,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"nan\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(nan),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !nan_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().change_tagged_to_float64(),
                            self.number_constant(nan),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            281
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<f64>, t = bit_eq::<_, TupleF64>(nan).to_matcher::<f64, f64, (), ()>());
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float64_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    282,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    nan_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_nan_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToFloat64WithNaNConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 277), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_nan_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTestVtable {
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
// change_tagged_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        293,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().change_tagged_to_int32(),
                            self.graph().new_node_with_node(self.simplified().change_float64_to_tagged(mode), param0),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            297
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(param0));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_change_float64_to_int32(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    298,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_int32_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToInt32WithChangeFloat64ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 291)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 291), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_int32_with_change_float64_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // change_tagged_to_int32
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_tagged_to_int32(),
            self.graph().new_node_with_node(self.simplified().change_int32_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            308
        );
        expect_eq_5!(
            param0.p(),
            Ptr::to(&mut reduction.replacement()),
            c"param0",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            309
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_int32_with_change_int32_to_tagged_test_test_info()
{
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToInt32WithChangeInt32ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 303), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_int32_with_change_int32_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE: rt::Const<
    (rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTestVtable {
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
// change_tagged_to_uint32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        319,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().change_tagged_to_uint32(),
                            self.graph().new_node_with_node(self.simplified().change_float64_to_tagged(mode), param0),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            323
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(param0));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_change_float64_to_uint32(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    324,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToUint32WithChangeFloat64ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 317), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_float64_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // change_tagged_to_uint32
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().change_tagged_to_uint32(),
            self.graph().new_node_with_node(self.simplified().change_uint32_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            334
        );
        expect_eq_5!(
            param0.p(),
            Ptr::to(&mut reduction.replacement()),
            c"param0",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            335
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_uint32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ChangeTaggedToUint32WithChangeUint32ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 329), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_uint32_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTestVtable {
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
// truncate_number_or_oddball_to_word32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        344,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"mode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(mode),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !mode_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().truncate_number_or_oddball_to_word32(),
                            self.graph().new_node_with_node(self.simplified().change_float64_to_tagged(mode), param0),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            348
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(param0));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_truncate_float64_to_word32(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    349,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    mode_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_truncate_tagged_to_word3_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TruncateTaggedToWord3WithChangeFloat64ToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 342)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 342), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 342), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest>::new_simplified_operator_reducer_test_truncate_tagged_to_word3_with_change_float64_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // truncate_number_or_oddball_to_word32
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    pub unsafe fn test_body(&self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        354,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let reduction = self.reduce(self.graph().new_node_with_node(
                            self.simplified().truncate_number_or_oddball_to_word32(),
                            self.number_constant(n),
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            357
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(double_to_int32(n)));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    358,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_truncate_tagged_to_word32_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TruncateTaggedToWord32WithConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 353)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 353), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 353), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest>::new_simplified_operator_reducer_test_truncate_tagged_to_word32_with_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTestVtable {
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
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    pub unsafe fn test_body(&self) {
        let effect = self.graph().start();
        let control = self.graph().start();
        for n in rt::values_in(INT32_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        368,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let r = self.reduce(self.graph().new_node_with_3_nodes(
                            self.simplified().checked_float64_to_int32(
                                CheckForMinusZeroMode::DontCheckForMinusZero,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            self.float64_constant(n as f64),
                            effect,
                            control,
                        ));
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            373
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(n));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    374,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_float64_to_int32_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedFloat64ToInt32WithConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 365)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 365), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest>::new_simplified_operator_reducer_test_checked_float64_to_int32_with_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTestVtable {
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
// CheckHeapObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let value = self.graph().new_node_with_node(self.simplified().change_bit_to_tagged(), param0);
        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
            self.simplified().check_heap_object(),
            value,
            effect,
            control,
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            388
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut reduction.replacement()),
            c"value",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            389
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckHeapObjectWithChangeBitToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 381), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_check_heap_object_with_change_bit_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // CheckHeapObject
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    pub unsafe fn test_body(&self) {
        let effect = self.graph().start();
        let control = self.graph().start();
        let mut heap_objects: [Handle_2<HeapObject>; 4] = [
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).empty_string()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).null_value()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).species_symbol()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).undefined_value()),
        ];
        for object in rt::values_in(heap_objects.p()) {
            let mut object_done = false;
            while !object_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        398,
                        t.shl_i8_array::<7>(Ptr::new(rt::literal(b"object\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(object),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !object_done {
                    {
                        let value = self.heap_constant_no_hole(object.p());
                        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
                            self.simplified().check_heap_object(),
                            value,
                            effect,
                            control,
                        ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            402
                        );
                        expect_eq_5!(
                            value.p(),
                            Ptr::to(&mut reduction.replacement()),
                            c"value",
                            c"reduction.replacement()",
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            403
                        );
                    }
                    object_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_heap_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckHeapObjectWithHeapConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 392)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 392), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 392), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest>::new_simplified_operator_reducer_test_check_heap_object_with_heap_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_heap_object(), param0, effect, control);
        let value = effect;
        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
            self.simplified().check_heap_object(),
            value,
            effect,
            control,
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            415
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut reduction.replacement()),
            c"value",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            416
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_check_heap_object_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckHeapObjectWithCheckHeapObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 407)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 407), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 407), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest>::new_simplified_operator_reducer_test_check_heap_object_with_check_heap_object_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTestVtable {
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
// CheckSmi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let effect = self.graph().start();
        let control = self.graph().start();
        let value = self.graph().new_node_with_node(self.simplified().change_int31_to_tagged_signed(), param0);
        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
            value,
            effect,
            control,
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            430
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut reduction.replacement()),
            c"value",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            431
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_change_int31_to_tagged_signed_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckSmiWithChangeInt31ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 422), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest>::new_simplified_operator_reducer_test_check_smi_with_change_int31_to_tagged_signed_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // CheckSmi
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTestVtable {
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
pub struct SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    pub unsafe fn test_body(&self) {
        let effect = self.graph().start();
        let control = self.graph().start();
        let value = self.number_constant(1.0);
        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
            value,
            effect,
            control,
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            440
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut reduction.replacement()),
            c"value",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            441
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckSmiWithNumberConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 434)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 434), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 434), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest>::new_simplified_operator_reducer_test_check_smi_with_number_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let mut effect = self.graph().start();
        let control = self.graph().start();
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
            param0,
            effect,
            control,
        );
        let value = effect;
        let reduction = self.reduce(self.graph().new_node_with_3_nodes(
            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
            value,
            effect,
            control,
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            452
        );
        expect_eq_5!(
            value.p(),
            Ptr::to(&mut reduction.replacement()),
            c"value",
            c"reduction.replacement()",
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            453
        );
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_check_smi_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckSmiWithCheckSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 444), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest>::new_simplified_operator_reducer_test_check_smi_with_check_smi_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest),
    pub setup:
        unsafe fn(*mut SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTestVtable {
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
// number_abs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    pub unsafe fn test_body(&self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        460,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let reduction = self.reduce(
                            self.graph().new_node_with_node(self.simplified().number_abs(), self.number_constant(n)),
                        );
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            463
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<f64>, t = <Matcher<f64>>::construct_from_value(rt::math::fabs(n)));
                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_number_constant(t));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_3 = make_predicate_formatter_from_matcher(t_2)
                            );
                            t_3.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    464,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_number_abs_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberAbsWithNumberConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 459), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest>::new_simplified_operator_reducer_test_number_abs_with_number_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // number_abs
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTestVtable {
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
// ObjectIsSmi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().object_is_smi(),
            self.graph().new_node_with_node(self.simplified().change_bit_to_tagged(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            476
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    477,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectIsSmiWithChangeBitToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 471)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 471), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 471), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_object_is_smi_with_change_bit_to_tagged_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // ObjectIsSmi
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTestVtable {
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
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    pub unsafe fn test_body(&self) {
        let param0 = self.parameter(0);
        let reduction = self.reduce(self.graph().new_node_with_node(
            self.simplified().object_is_smi(),
            self.graph().new_node_with_node(self.simplified().change_int31_to_tagged_signed(), param0),
        ));
        assert_true!(
            reduction.changed(),
            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
            c"reduction.Changed()",
            486
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_true_constant());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"reduction.replacement()".p(), Ptr::to(&mut reduction.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                    487,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_change_int31_to_tagged_signed_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectIsSmiWithChangeInt31ToTaggedSigned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 481), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest>::new_simplified_operator_reducer_test_object_is_smi_with_change_int31_to_tagged_signed_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTestVtable {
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
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    pub unsafe fn test_body(&self) {
        let mut heap_objects: [Handle_2<HeapObject>; 4] = [
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).empty_string()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).null_value()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).species_symbol()),
            Handle_2::<HeapObject>::from_handle(TestWithNativeContext::factory(self).undefined_value()),
        ];
        for o in rt::values_in(heap_objects.p()) {
            let mut o_done = false;
            while !o_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        494,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"o\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(o),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !o_done {
                    {
                        let reduction =
                            self.reduce(self.graph().new_node_with_node(
                                self.simplified().object_is_smi(),
                                self.heap_constant_no_hole(o.p()),
                            ));
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            497
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<Ptr<Node>>, t = self.is_false_constant());
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_2 = make_predicate_formatter_from_matcher(t)
                            );
                            t_2.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    498,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    o_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_heap_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectIsSmiWithHeapConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 490), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest>::new_simplified_operator_reducer_test_object_is_smi_with_heap_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTestVtable {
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
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    pub unsafe fn test_body(&self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        503,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(n),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !n_done {
                    {
                        let reduction = self.reduce(
                            self.graph().new_node_with_node(self.simplified().object_is_smi(), self.number_constant(n)),
                        );
                        assert_true!(
                            reduction.changed(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                            c"reduction.Changed()",
                            506
                        );
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(Matcher<Ptr<Node>>, t = self.is_boolean_constant(is_smi_double(n)));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_2 = make_predicate_formatter_from_matcher(t)
                            );
                            t_2.call(
                                gtest_ar.p(),
                                c"reduction.replacement()".p(),
                                Ptr::to(&mut reduction.replacement()),
                            );
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    507,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    n_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectIsSmiWithNumberConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 502)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 502), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest>::new_simplified_operator_reducer_test_object_is_smi_with_number_constant_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTestVtable {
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
// checked_int32_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let effect = self.graph().start();
        let control = self.graph().start();
        for a in rt::values_in(INT32_VALUES.p()) {
            let mut a_done = false;
            while !a_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        519,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"a\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(a),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !a_done {
                    for b in rt::values_in(INT32_VALUES.p()) {
                        let mut b_done = false;
                        while !b_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    520,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"b\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(b),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !b_done {
                                let add1 = self.graph().new_node_with_4_nodes(
                                    self.simplified().checked_int32_add(),
                                    p0,
                                    self.int32_constant(a),
                                    effect,
                                    control,
                                );
                                let add2 = self.graph().new_node_with_4_nodes(
                                    self.simplified().checked_int32_add(),
                                    add1,
                                    self.int32_constant(b),
                                    add1,
                                    control,
                                );
                                let r = self.reduce(add2);
                                let mut c: i32 = 0;
                                let overflow = signed_add_overflow32(a, b, c.p());
                                if (a >= 0) == (b >= 0) && !overflow {
                                    assert_true!(
                                        r.changed(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"r.Changed()",
                                        530
                                    );
                                    let new_node = r.replacement();
                                    assert_eq!(
                                        Ptr::to(&mut new_node.opcode()),
                                        Ptr::to(&mut IrOpcodeValue::CheckedInt32Add),
                                        IrOpcodeValue,
                                        IrOpcodeValue,
                                        c"new_node->opcode()",
                                        c"IrOpcode::kCheckedInt32Add",
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        532
                                    );
                                    assert_eq_4!(
                                        Ptr::to(&mut new_node.input_at(0)),
                                        p0.p(),
                                        c"new_node->InputAt(0)",
                                        c"p0",
                                        533
                                    );
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        {
                                            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(c));
                                            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
                                            rt::object!(
                                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                t_3 = make_predicate_formatter_from_matcher(t_2)
                                            );
                                            t_3.call(
                                                gtest_ar.p(),
                                                c"new_node->InputAt(1)".p(),
                                                Ptr::to(&mut new_node.input_at(1)),
                                            );
                                        }
                                        let _gtest_ar = rt::guard(gtest_ar.p());
                                        if !gtest_ar.to_bool() {
                                            rt::object!(t = Message::construct());
                                            rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 534, gtest_ar.failure_message()));
                                            t_2.assign(t);
                                        }
                                    }
                                    assert_eq_4!(
                                        Ptr::to(&mut new_node.input_at(2)),
                                        effect.p(),
                                        c"new_node->InputAt(2)",
                                        c"effect",
                                        535
                                    );
                                    assert_eq_4!(
                                        Ptr::to(&mut new_node.input_at(3)),
                                        control.p(),
                                        c"new_node->InputAt(3)",
                                        c"control",
                                        536
                                    );
                                    expect_true_2!(
                                        add1.uses().empty(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"add1->uses().empty()",
                                        537
                                    );
                                } else {
                                    assert_false_2!(
                                        r.changed(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"r.Changed()",
                                        539
                                    );
                                }
                                b_done = true;
                            }
                        }
                    }
                    a_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedInt32AddConsecutivelyWithConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 515), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest>::new_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // checked_int32_add
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTestVtable {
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
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    pub base: SimplifiedOperatorReducerTest,
}

rt::derives!(SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest, base: SimplifiedOperatorReducerTest);

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let effect = self.graph().start();
        let control = self.graph().start();
        for a in rt::values_in(INT32_VALUES.p()) {
            let mut a_done = false;
            while !a_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                        550,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"a\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(a),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !a_done {
                    for b in rt::values_in(INT32_VALUES.p()) {
                        let mut b_done = false;
                        while !b_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(),
                                    551,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"b\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(b),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !b_done {
                                {
                                    let add1 = self.graph().new_node_with_4_nodes(
                                        self.simplified().checked_int32_add(),
                                        p0,
                                        self.int32_constant(a),
                                        effect,
                                        control,
                                    );
                                    let add2 = self.graph().new_node_with_4_nodes(
                                        self.simplified().checked_int32_add(),
                                        add1,
                                        self.int32_constant(b),
                                        add1,
                                        control,
                                    );
                                    let add3 = self.graph().new_node_with_4_nodes(
                                        self.simplified().checked_int32_add(),
                                        add1,
                                        self.int32_constant(b),
                                        effect,
                                        control,
                                    );
                                    // No changed since add1 has other value uses.
                                    let mut r = self.reduce(add2);
                                    assert_false!(
                                        r.changed(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"r.Changed()",
                                        561
                                    );
                                    r = self.reduce(add3);
                                    assert_false_2!(
                                        r.changed(),
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc",
                                        c"r.Changed()",
                                        563
                                    );
                                }
                                b_done = true;
                            }
                        }
                    }
                    a_done = true;
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_no_changed_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SimplifiedOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckedInt32AddConsecutivelyWithConstantsNoChanged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_type_id_simplified_operator_reducer_test(), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 546), SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest>(TestFactoryImpl::<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest>::new_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_no_changed_test())).0).release().cast())
    };
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SimplifiedOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTestVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest),
    pub set_up: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest),
    pub tear_down: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest),
    pub test_body: unsafe fn(*mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest),
    pub setup: unsafe fn(
        *mut SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_VTABLE:
    rt::Const<(rt::VTable<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTestVtable {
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
