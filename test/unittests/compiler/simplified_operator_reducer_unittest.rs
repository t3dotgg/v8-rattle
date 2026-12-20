// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-reducer-unittest.cc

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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::simplified_operator_reducer::SimplifiedOperatorReducer;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{double_to_int32, fast_i2_d, is_smi_double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Symbol;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::string::InternalizedString;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_change_float64_to_int32, is_change_float64_to_uint32, is_change_int32_to_float64, is_change_uint32_to_float64,
    is_float64_constant, is_int32_constant, is_number_constant, is_truncate_float64_to_word32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_simplified_operator_reducer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::testing::gmock_support::{BitEqMatcherP, bit_eq};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImplF64, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest {
    pub base: GraphTest,
    pub simplified: SimplifiedOperatorBuilder,
}

impl SimplifiedOperatorReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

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
            reducer = SimplifiedOperatorReducer::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                GraphTest::broker(this as *mut GraphTest),
                BranchSemantics::JS
            )
        );
        SimplifiedOperatorReducer::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestVtable {
            destroy: SimplifiedOperatorReducerTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::boolean_not(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::boolean_not(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        117,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BooleanNotWithBooleanNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrSimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest>,
                >(TestFactoryImplVtable::<
                    SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest,
                >::new_simplified_operator_reducer_test_boolean_not_with_boolean_not_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_BOOLEAN_NOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // boolean_not
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTestVtable {
        destroy: SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestBooleanNotWithBooleanNotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction0 = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::boolean_not(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::false_constant(this as *mut GraphTest),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction0.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction0.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction0.replacement()".as_ptr(), &reduction0.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_boolean_not_with_false_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BooleanNotWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrSimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest>,
                >(TestFactoryImplVtable::<
                    SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest,
                >::new_simplified_operator_reducer_test_boolean_not_with_false_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_FALSE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestBooleanNotWithFalseConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction1 = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::boolean_not(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::true_constant(this as *mut GraphTest),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction1.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction1.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction1.replacement()".as_ptr(), &reduction1.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_boolean_not_with_true_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BooleanNotWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrSimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest>,
                >(TestFactoryImplVtable::<
                    SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest,
                >::new_simplified_operator_reducer_test_boolean_not_with_true_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_BOOLEAN_NOT_WITH_TRUE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestBooleanNotWithTrueConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// change_tagged_to_bit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_tagged_to_bit(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_change_tagged_to_bit_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeBitToTaggedWithChangeTaggedToBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_change_tagged_to_bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_CHANGE_TAGGED_TO_BIT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // change_tagged_to_bit
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeBitToTaggedWithChangeTaggedToBitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::int32_constant(this as *mut GraphTest, 0),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_zero_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeBitToTaggedWithZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    149,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                149,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                149,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_zero_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ZERO_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeBitToTaggedWithZeroConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::int32_constant(this as *mut GraphTest, 1),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_bit_to_tagged_with_one_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeBitToTaggedWithOneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest>::new_simplified_operator_reducer_test_change_bit_to_tagged_with_one_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_BIT_TO_TAGGED_WITH_ONE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeBitToTaggedWithOneConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// change_tagged_to_bit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_bit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::false_constant(this as *mut GraphTest),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), 0);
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
                    &raw mut gtest_ar, t_3.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_false_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToBitWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_false_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_FALSE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // change_tagged_to_bit
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToBitWithFalseConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_bit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::true_constant(this as *mut GraphTest),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), 1);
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
                    &raw mut gtest_ar, t_3.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_true_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToBitWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_true_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_TRUE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToBitWithTrueConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_bit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_bit_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToBitWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_change_tagged_to_bit_with_change_bit_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_BIT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToBitWithChangeBitToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// ChangeFloat64ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            194,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        for n in rt::values_in(FLOAT64_VALUES.p()) {
                            let mut n_done = false;
                            while !n_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            195,
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"n\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                n,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !n_done {
                                        let reduction = SimplifiedOperatorReducerTest::reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            TFGraph::new_node_operator_node(
                                                GraphTest::graph(this as *mut GraphTest),
                                                SimplifiedOperatorBuilder::change_float64_to_tagged(
                                                    SimplifiedOperatorReducerTest::simplified(
                                                        this as *mut SimplifiedOperatorReducerTest,
                                                    ),
                                                    mode,
                                                ),
                                                GraphTest::float64_constant(this as *mut GraphTest, n),
                                            ),
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 198, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"reduction.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                let mut t = rt::room!(BitEqMatcherP<f64>);
                                                rt::temp!(t_2, Matcher<f64>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                                    is_number_constant(t_3.p(), {
                                                        MatcherBaseImplF64::to_f64_matcher_2(t_2.p(), {
                                                            t = bit_eq::<f64>(n);
                                                            &raw const t.base
                                                        });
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
                                                    c"reduction.replacement()".as_ptr(),
                                                    &reduction.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 199, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        n_done = true;
                                    }
                                }
                            }
                        }
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_float64_to_tagged_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeFloat64ToTaggedWithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest>::new_simplified_operator_reducer_test_change_float64_to_tagged_with_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeFloat64ToTagged
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            207,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_float64_to_tagged(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                    mode,
                                ),
                                TFGraph::new_node_operator_node(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::change_tagged_to_float64(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                            __data:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        211,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_float64_to_tagged_with_change_tagged_to_float64_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeFloat64ToTaggedWithChangeTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test,
                    >::new_simplified_operator_reducer_test_change_float64_to_tagged_with_change_tagged_to_float64_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_FLOAT64_TO_TAGGED_WITH_CHANGE_TAGGED_TO_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64TestVtable {
            destroy: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeFloat64ToTaggedWithChangeTaggedToFloat64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// ChangeInt32ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in rt::values_in(INT32_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            220,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_int32_to_tagged(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::int32_constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        223,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_2, Matcher<f64>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_number_constant(t_3.p(), {
                                        MatcherBaseImplF64::to_f64_matcher_2(t_2.p(), {
                                            t = bit_eq::<f64>(fast_i2_d(n));
                                            &raw const t.base
                                        });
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        224,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_int32_to_tagged_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeInt32ToTaggedWithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest>::new_simplified_operator_reducer_test_change_int32_to_tagged_with_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_INT32_TO_TAGGED_WITH_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeInt32ToTagged
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeInt32ToTaggedWithConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// ChangeTaggedToFloat64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            236,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_tagged_to_float64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::new_node_operator_node(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::change_float64_to_tagged(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                        mode,
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        240,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                c"param0".as_ptr(),
                                c"reduction.replacement()".as_ptr(),
                                &raw const param0,
                                &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        241,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToFloat64WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_float64_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToFloat64
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeFloat64ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_float64(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_int32_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    is_change_int32_to_float64(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), param0);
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
                    &raw mut gtest_ar, t_3.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_int32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToFloat64WithChangeInt32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_int32_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeInt32ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_float64(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_uint32_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    is_change_uint32_to_float64(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), param0);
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
                    &raw mut gtest_ar, t_3.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_change_uint32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToFloat64WithChangeUint32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_float64_with_change_uint32_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithChangeUint32ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            268,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_tagged_to_float64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::number_constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        271,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_2, Matcher<f64>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_float64_constant(t_3.p(), {
                                        MatcherBaseImplF64::to_f64_matcher_2(t_2.p(), {
                                            t = bit_eq::<f64>(n);
                                            &raw const t.base
                                        });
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        272,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToFloat64WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for nan in rt::values_in(NANS.p()) {
            let mut nan_done = false;
            while !nan_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            278,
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
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_tagged_to_float64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::number_constant(this as *mut GraphTest, nan),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        281,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_2, Matcher<f64>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_float64_constant(t_3.p(), {
                                        MatcherBaseImplF64::to_f64_matcher_2(t_2.p(), {
                                            t = bit_eq::<f64>(nan);
                                            &raw const t.base
                                        });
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        282,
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
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_float64_with_nan_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToFloat64WithNaNConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                277,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest>::new_simplified_operator_reducer_test_change_tagged_to_float64_with_nan_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_FLOAT64_WITH_NAN_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToFloat64WithNaNConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// change_tagged_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            293,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_tagged_to_int32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::new_node_operator_node(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::change_float64_to_tagged(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                        mode,
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        297,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                    is_change_float64_to_int32(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), param0);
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        298,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_int32_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToInt32WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_int32_with_change_float64_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // change_tagged_to_int32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeFloat64ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_int32(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_int32_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        308,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_int32_with_change_int32_to_tagged_test_test_info()
{
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToInt32WithChangeInt32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest,
                        >::new_simplified_operator_reducer_test_change_tagged_to_int32_with_change_int32_to_tagged_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_INT32_WITH_CHANGE_INT32_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTestVtable {
        destroy: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestChangeTaggedToInt32WithChangeInt32ToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// change_tagged_to_uint32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            319,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::change_tagged_to_uint32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::new_node_operator_node(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::change_float64_to_tagged(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                        mode,
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        323,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                    is_change_float64_to_uint32(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), param0);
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        324,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToUint32WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_float64_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // change_tagged_to_uint32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeFloat64ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::change_tagged_to_uint32(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_uint32_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_uint32_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ChangeTaggedToUint32WithChangeUint32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrSimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest,
                    >::new_simplified_operator_reducer_test_change_tagged_to_uint32_with_change_uint32_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHANGE_TAGGED_TO_UINT32_WITH_CHANGE_UINT32_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestChangeTaggedToUint32WithChangeUint32ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// truncate_number_or_oddball_to_word32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            344,
                            Message::shl_3::<CheckForMinusZeroMode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"mode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::new_node_operator_node(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::change_float64_to_tagged(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                        mode,
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        348,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                    is_truncate_float64_to_word32(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), param0);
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        349,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        mode_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_truncate_tagged_to_word3_with_change_float64_to_tagged_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TruncateTaggedToWord3WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    342,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                342,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                342,
            ),
            UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest,
                    >::new_simplified_operator_reducer_test_truncate_tagged_to_word3_with_change_float64_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD3_WITH_CHANGE_FLOAT64_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // truncate_number_or_oddball_to_word32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTestVtable {
            destroy: SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestTruncateTaggedToWord3WithChangeFloat64ToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            354,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::truncate_number_or_oddball_to_word32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::number_constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        357,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t, Matcher<i32>);
                                rt::temp!(t_2, Matcher<*mut Node>);
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_int32_constant(t_2.p(), {
                                        <Matcher<i32>>::construct_from_value(t.p(), double_to_int32(n));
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        358,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_truncate_tagged_to_word32_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TruncateTaggedToWord32WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrSimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest>::new_simplified_operator_reducer_test_truncate_tagged_to_word32_with_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_TRUNCATE_TAGGED_TO_WORD32_WITH_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestTruncateTaggedToWord32WithConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for n in rt::values_in(INT32_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            368,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let r = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_node_node_operator_3(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::checked_float64_to_int32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                    CheckForMinusZeroMode::DontCheckForMinusZero,
                                    &FeedbackSource::new(),
                                ),
                                GraphTest::float64_constant(this as *mut GraphTest, n as f64),
                                effect,
                                control,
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
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::FatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        373,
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
                                rt::temp!(t, Matcher<i32>);
                                rt::temp!(t_2, Matcher<*mut Node>);
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_int32_constant(t_2.p(), {
                                        <Matcher<i32>>::construct_from_value(t.p(), n);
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
                                    &raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement()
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        374,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_float64_to_int32_with_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckedFloat64ToInt32WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                365,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest>::new_simplified_operator_reducer_test_checked_float64_to_int32_with_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_FLOAT64_TO_INT32_WITH_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckedFloat64ToInt32WithConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckHeapObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
        );
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::check_heap_object(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                value,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckHeapObjectWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_check_heap_object_with_change_bit_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckHeapObject
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckHeapObjectWithChangeBitToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let heap_objects: [Handle<HeapObject>; 4] = [
            Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Symbol>(FactoryBase::<Factory>::species_symbol::<Isolate>(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        ];
        for object in rt::values_in(&raw const heap_objects) {
            let mut object_done = false;
            while !object_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            398,
                            Message::shl_2::<Handle<HeapObject>, HeapObject>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<7>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"object\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                object,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !object_done {
                        let value = GraphTest::heap_constant_no_hole(this as *mut GraphTest, &raw const object);
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_node_node_operator_3(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::check_heap_object(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                value,
                                effect,
                                control,
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        402,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                c"value".as_ptr(),
                                c"reduction.replacement()".as_ptr(),
                                &raw const value,
                                &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        403,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        object_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_heap_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckHeapObjectWithHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    392,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                392,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest>::new_simplified_operator_reducer_test_check_heap_object_with_heap_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_HEAP_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckHeapObjectWithHeapConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_heap_object(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
            effect,
            control,
        );
        let value = effect;
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::check_heap_object(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                value,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        416,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_heap_object_with_check_heap_object_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckHeapObjectWithCheckHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                407,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest>::new_simplified_operator_reducer_test_check_heap_object_with_check_heap_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_HEAP_OBJECT_WITH_CHECK_HEAP_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckHeapObjectWithCheckHeapObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckSmi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::change_int31_to_tagged_signed(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
        );
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::check_smi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        430,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_change_int31_to_tagged_signed_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckSmiWithChangeInt31ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                422,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest>::new_simplified_operator_reducer_test_check_smi_with_change_int31_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckSmi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckSmiWithChangeInt31ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = GraphTest::number_constant(this as *mut GraphTest, 1.0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::check_smi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckSmiWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest>,
                >(TestFactoryImplVtable::<
                    SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest,
                >::new_simplified_operator_reducer_test_check_smi_with_number_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckSmiWithNumberConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_smi(
                SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                &FeedbackSource::new(),
            ),
            param0,
            effect,
            control,
        );
        let value = effect;
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::check_smi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        452,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_check_smi_with_check_smi_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckSmiWithCheckSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest>::new_simplified_operator_reducer_test_check_smi_with_check_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECK_SMI_WITH_CHECK_SMI_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckSmiWithCheckSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// number_abs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            460,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::number_abs(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::number_constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        463,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                        <Matcher<f64>>::construct_from_value(t.p(), rt::math::fabs(n));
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
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        464,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_number_abs_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NumberAbsWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                459,
            ),
            UniquePtrSimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest>,
                >(TestFactoryImplVtable::<
                    SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest,
                >::new_simplified_operator_reducer_test_number_abs_with_number_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_NUMBER_ABS_WITH_NUMBER_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // number_abs
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestNumberAbsWithNumberConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// object_is_smi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::object_is_smi(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_bit_to_tagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_change_bit_to_tagged_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ObjectIsSmiWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    471,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                471,
            ),
            UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest>::new_simplified_operator_reducer_test_object_is_smi_with_change_bit_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_BIT_TO_TAGGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // object_is_smi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTestVtable {
        destroy: SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestObjectIsSmiWithChangeBitToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let param0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::object_is_smi(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::new_node_operator_node(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::change_int31_to_tagged_signed(
                        SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    ),
                    param0,
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                            __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                    &raw mut gtest_ar, t_2.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement()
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_change_int31_to_tagged_signed_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ObjectIsSmiWithChangeInt31ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest,
                        >::new_simplified_operator_reducer_test_object_is_smi_with_change_int31_to_tagged_signed_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_CHANGE_INT31_TO_TAGGED_SIGNED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTestVtable {
        destroy: SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestObjectIsSmiWithChangeInt31ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap_objects: [Handle<HeapObject>; 4] = [
            Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Symbol>(FactoryBase::<Factory>::species_symbol::<Isolate>(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext)
                    as *mut FactoryBase<Factory>,
            )),
        ];
        for o in rt::values_in(&raw const heap_objects) {
            let mut o_done = false;
            while !o_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            494,
                            Message::shl_2::<Handle<HeapObject>, HeapObject>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"o\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                o,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !o_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::object_is_smi(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::heap_constant_no_hole(this as *mut GraphTest, &raw const o),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        497,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                    &raw mut gtest_ar,
                                    t_2.live(),
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        498,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        o_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_heap_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ObjectIsSmiWithHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest>::new_simplified_operator_reducer_test_object_is_smi_with_heap_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_HEAP_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestObjectIsSmiWithHeapConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for n in rt::values_in(FLOAT64_VALUES.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            503,
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"n\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::object_is_smi(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::number_constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(reduction.changed()),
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
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        506,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                    GraphTest::is_boolean_constant(t.p(), this as *mut GraphTest, is_smi_double(n));
                                    t.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar,
                                    t_2.live(),
                                    c"reduction.replacement()".as_ptr(),
                                    &reduction.replacement(),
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        507,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        n_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_object_is_smi_with_number_constant_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ObjectIsSmiWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                502,
            ),
            UniquePtrSimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest>::new_simplified_operator_reducer_test_object_is_smi_with_number_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_OBJECT_IS_SMI_WITH_NUMBER_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTestVtable {
        destroy: SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestObjectIsSmiWithNumberConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_int32_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for a in rt::values_in(INT32_VALUES.p()) {
            let mut a_done = false;
            while !a_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            519,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"a\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                a,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !a_done {
                        for b in rt::values_in(INT32_VALUES.p()) {
                            let mut b_done = false;
                            while !b_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            520,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"b\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                b,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !b_done {
                                        let add1 = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            p0,
                                            GraphTest::int32_constant(this as *mut GraphTest, a),
                                            effect,
                                            control,
                                        );
                                        let add2 = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::int32_constant(this as *mut GraphTest, b),
                                            add1,
                                            control,
                                        );
                                        let r = SimplifiedOperatorReducerTest::reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add2,
                                        );
                                        let mut c: i32 = 0;
                                        let overflow = signed_add_overflow32(a, b, &raw mut c);
                                        if (a >= 0) == (b >= 0) && !overflow {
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
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 530, <basic_string<i8>>::to_string_view({
                                                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_2.live()
                                                        }));
                                                        AssertHelper::assign(t_3.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                            let new_node = r.replacement();
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->opcode()".as_ptr(),
                                                    c"IrOpcode::kCheckedInt32Add".as_ptr(),
                                                    &Node::opcode(new_node),
                                                    &IrOpcodeValue::CheckedInt32Add,
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 532, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<*mut Node, *mut Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(0)".as_ptr(),
                                                    c"p0".as_ptr(),
                                                    &Node::input_at(new_node, 0),
                                                    &raw const p0,
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 533, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(t, Matcher<i32>);
                                                    rt::temp!(t_2, Matcher<*mut Node>);
                                                    rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                        t_3.p(),
                                                        {
                                                            is_int32_constant(t_2.p(), {
                                                                <Matcher<i32>>::construct_from_value(t.p(), c);
                                                                t.live()
                                                            });
                                                            t_2.live()
                                                        },
                                                    );
                                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                        *mut Node,
                                                        *mut Node,
                                                        0,
                                                        MatcherCastImplNodePtrMatcherNode,
                                                    >(
                                                        &raw mut gtest_ar,
                                                        t_3.live(),
                                                        c"new_node->InputAt(1)".as_ptr(),
                                                        &Node::input_at(new_node, 1),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 534, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a_2);
                                                    }
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<*mut Node, *mut Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(2)".as_ptr(),
                                                    c"effect".as_ptr(),
                                                    &Node::input_at(new_node, 2),
                                                    &raw const effect,
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 535, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<*mut Node, *mut Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(3)".as_ptr(),
                                                    c"control".as_ptr(),
                                                    &Node::input_at(new_node, 3),
                                                    &raw const control,
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::FatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 536, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                rt::scoped!(
                                                    AssertionResultExpectation,
                                                    gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::from_bool(NodeUses::empty(
                                                            &Node::uses(add1)
                                                        )),
                                                        expected_result: true
                                                    }
                                                );
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, basic_string<i8>);
                                                        rt::temp!(t_3, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 537, <basic_string<i8>>::to_string_view({
                                                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"add1->uses().empty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_2.live()
                                                        }));
                                                        AssertHelper::assign(t_3.live(), a_2);
                                                    }
                                                }
                                            }
                                        } else {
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
                                                        let a_2 = t.live() as *const Message;
                                                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 539, <basic_string<i8>>::to_string_view({
                                                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                            t_2.live()
                                                        }));
                                                        AssertHelper::assign(t_3.live(), a_2);
                                                    }
                                                    return;
                                                }
                                            }
                                        }
                                        b_done = true;
                                    }
                                }
                            }
                        }
                        a_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_test_test_info() {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckedInt32AddConsecutivelyWithConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                515,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest,
                        >::new_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_int32_add
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTestVtable {
        destroy: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest::destroy,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    pub base: SimplifiedOperatorReducerTest,
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for a in rt::values_in(INT32_VALUES.p()) {
            let mut a_done = false;
            while !a_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            550,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"a\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                a,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !a_done {
                        for b in rt::values_in(INT32_VALUES.p()) {
                            let mut b_done = false;
                            while !b_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            551,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"b\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                b,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !b_done {
                                        let add1 = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            p0,
                                            GraphTest::int32_constant(this as *mut GraphTest, a),
                                            effect,
                                            control,
                                        );
                                        let add2 = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::int32_constant(this as *mut GraphTest, b),
                                            add1,
                                            control,
                                        );
                                        let add3 = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::int32_constant(this as *mut GraphTest, b),
                                            effect,
                                            control,
                                        );
                                        // No changed since add1 has other value uses.
                                        let mut r = SimplifiedOperatorReducerTest::reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add2,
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
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a_2 = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 561, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a_2);
                                                }
                                                return;
                                            }
                                        }
                                        r = SimplifiedOperatorReducerTest::reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add3,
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
                                                    rt::temp!(t_2, basic_string<i8>);
                                                    rt::temp!(t_3, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a_2 = t.live() as *const Message;
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size: 69, _of: std::marker::PhantomData }, 563, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                        t_2.live()
                                                    }));
                                                    AssertHelper::assign(t_3.live(), a_2);
                                                }
                                                return;
                                            }
                                        }
                                        b_done = true;
                                    }
                                }
                            }
                        }
                        a_done = true;
                    }
                }
            }
        }
    }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_no_changed_test_test_info()
 {
    *SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SimplifiedOperatorReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CheckedInt32AddConsecutivelyWithConstantsNoChanged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_simplified_operator_reducer_test(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrSimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest>>(TestFactoryImplVtable::<SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest>::new_simplified_operator_reducer_test_checked_int32_add_consecutively_with_constants_no_changed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOperatorReducerTest::construct(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) = &raw const SIMPLIFIED_OPERATOR_REDUCER_TEST_CHECKED_INT32_ADD_CONSECUTIVELY_WITH_CONSTANTS_NO_CHANGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOperatorReducerTest::destroy(this as *mut SimplifiedOperatorReducerTest);
    }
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
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTestVtable {
            destroy: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SimplifiedOperatorReducerTestCheckedInt32AddConsecutivelyWithConstantsNoChangedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
