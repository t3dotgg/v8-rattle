// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/simplified-operator-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5a2a_c5a2a, __Cr_unique_ptr_81e2_881e2, __Cr_unique_ptr_8561_c8561,
    __Cr_unique_ptr_8ce7_585c4567e0588ce7, __Cr_unique_ptr_d68e_0d68e, __Cr_unique_ptr_db73_fdb73, make_unique_T_712,
    unique_ptr_071b, unique_ptr_084b, unique_ptr_1333, unique_ptr_168c, unique_ptr_288c, unique_ptr_2a10,
    unique_ptr_338b, unique_ptr_3dba, unique_ptr_51f3, unique_ptr_5aae, unique_ptr_6145, unique_ptr_6cb0,
    unique_ptr_75c2, unique_ptr_7ed9, unique_ptr_879d, unique_ptr_895f, unique_ptr_a3f7, unique_ptr_a4e0,
    unique_ptr_ac6c, unique_ptr_acfc, unique_ptr_b1cd, unique_ptr_baed, unique_ptr_c105, unique_ptr_c94e,
    unique_ptr_ceef, unique_ptr_d6a6, unique_ptr_dd44, unique_ptr_e15b, unique_ptr_e399, unique_ptr_e7c6,
    unique_ptr_fa51,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bits::SignedAddOverflow32;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::branch_semantics;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::{Node, Node_Uses};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::simplified_operator_reducer::SimplifiedOperatorReducer;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{DoubleToInt32, FastI2D, IsSmiDouble};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Symbol;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::string::InternalizedString;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    IsChangeFloat64ToInt32, IsChangeFloat64ToUint32, IsChangeInt32ToFloat64, IsChangeUint32ToFloat64,
    IsFloat64Constant, IsInt32Constant, IsNumberConstant, IsTruncateFloat64ToWord32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SimplifiedOperatorReducerTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::testing::gmock_support::{BitEq, BitEqMatcherP};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImpl_BitEqMatcherP_f64, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest {
    pub base: GraphTest,
    pub simplified_: SimplifiedOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest),
    pub Setup: unsafe fn(*mut SimplifiedOperatorReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_VTABLE: rt::Const<(rt::VTable<SimplifiedOperatorReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerTest_vtable {
            destroy: SimplifiedOperatorReducerTest::dtor,
            delete: |p0| unsafe {
                SimplifiedOperatorReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SimplifiedOperatorReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(javascript, JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            javascript,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        rt::local!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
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
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(reducer, SimplifiedOperatorReducer);
        SimplifiedOperatorReducer::ctor(
            reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            GraphTest::broker(this as *mut GraphTest),
            branch_semantics::kJS,
        );
        let _reducer = rt::guard(reducer);
        SimplifiedOperatorReducer::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

pub static kFloat64Values: rt::Const<[f64; 100]> = rt::Const::new([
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

pub static kInt32Values: rt::Const<[i32; 100]> = rt::Const::new([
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

pub static kNaNs: rt::Const<[f64; 4]> = rt::Const::new([
    f64::from_bits(0xFFF8000000000000),
    f64::NAN,
    f64::from_bits(0x7FFFFFFFFFFFFFFF),
    f64::from_bits(0xFFFFFFFFFFFFFFFF),
]);

pub static kCheckForMinusZeroModes: rt::Const<[CheckForMinusZeroMode; 2]> =
    rt::Const::new([check_for_minus_zero_mode::kDontCheckForMinusZero, check_for_minus_zero_mode::kCheckForMinusZero]);

// -----------------------------------------------------------------------------
// BooleanNot

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // BooleanNot
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::BooleanNot(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::BooleanNot(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_test_info_() {
    *SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5aae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BooleanNotWithBooleanNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_5aae::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test,
                >::internal_new_ba529());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_BooleanNotWithBooleanNot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction0 = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::BooleanNot(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::FalseConstant(this as *mut GraphTest),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction0.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction0.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsTrueConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction0.replacement()".as_ptr(), &reduction0.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BooleanNotWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_a4e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test,
                >::internal_new_8b3d7ae346a9b2c7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_BooleanNotWithFalseConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction1 = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::BooleanNot(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::TrueConstant(this as *mut GraphTest),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction1.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction1.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsFalseConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction1.replacement()".as_ptr(), &reduction1.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c94e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BooleanNotWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_c94e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test,
                >::internal_new_8b8c7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_BooleanNotWithTrueConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeTaggedToBit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToBit
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeTaggedToBit(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeBitToTaggedWithChangeTaggedToBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                140,
            ),
            unique_ptr_51f3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test,
                >::internal_new_e1532());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithChangeTaggedToBit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::Int32Constant(this as *mut GraphTest, 0),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsFalseConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5a2a_c5a2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeBitToTaggedWithZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                149,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                149,
            ),
            __Cr_unique_ptr_5a2a_c5a2a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test,
                >::internal_new_ce275());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithZeroConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::Int32Constant(this as *mut GraphTest, 1),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsTrueConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeBitToTaggedWithOneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_75c2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test,
                >::internal_new_d98f6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeBitToTaggedWithOneConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeTaggedToBit

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToBit
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToBit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::FalseConstant(this as *mut GraphTest),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_7, Matcher_i32);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsInt32Constant(t_6.p(), {
                        Matcher_i32::ctor(t_7.p(), 0);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ed9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToBitWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_7ed9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test,
                >::internal_new_279e4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithFalseConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToBit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                GraphTest::TrueConstant(this as *mut GraphTest),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_7, Matcher_i32);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsInt32Constant(t_6.p(), {
                        Matcher_i32::ctor(t_7.p(), 1);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_338b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToBitWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_338b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test,
                >::internal_new_e33cf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithTrueConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToBit(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c105);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToBitWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                181,
            ),
            unique_ptr_c105::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test,
                >::internal_new_449c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToBitWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeFloat64ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeFloat64ToTagged
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_194, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_194,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            194,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_194 = rt::guard(gtest_trace_194);
                    while !mode_done {
                        for n in rt::values_in(kFloat64Values.p()) {
                            let mut n_done = false;
                            while !n_done {
                                {
                                    rt::local!(gtest_trace_195, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_195,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            195,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"n".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                n,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_195 = rt::guard(gtest_trace_195);
                                    while !n_done {
                                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                                GraphTest::graph(this as *mut GraphTest),
                                                SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
                                                    SimplifiedOperatorReducerTest::simplified(
                                                        this as *mut SimplifiedOperatorReducerTest,
                                                    ),
                                                    mode,
                                                ),
                                                GraphTest::Float64Constant(this as *mut GraphTest, n),
                                            ),
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, basic_string<i8>);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 198, <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"reduction.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                let mut t_10 = rt::room!(BitEqMatcherP<f64>);
                                                rt::temp!(t_9, Matcher<f64>);
                                                rt::temp!(t_8, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                                                    IsNumberConstant(t_8.p(), {
                                                        MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(
                                                            t_9.p(),
                                                            {
                                                                t_10 = BitEq::<f64>(n);
                                                                &raw const t_10.base
                                                            },
                                                        );
                                                        t_9.live()
                                                    });
                                                    t_8.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_11, Message);
                                                    rt::temp!(t_13, AssertHelper);
                                                    Message::ctor(t_11.p());
                                                    let a_12 = t_11.live() as *const Message;
                                                    AssertHelper::ctor(t_13.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 199, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_13.live(), a_12);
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

pub static SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeFloat64ToTaggedWithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_e7c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test,
                >::internal_new_95c7a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_207, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_207,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            207,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_207 = rt::guard(gtest_trace_207);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                    mode,
                                ),
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::ChangeTaggedToFloat64(
                                        SimplifiedOperatorReducerTest::simplified(
                                            this as *mut SimplifiedOperatorReducerTest,
                                        ),
                                    ),
                                    param0,
                                ),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: false,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        211,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
                                                c"true".as_ptr(),
                                                c"false".as_ptr(),
                                            );
                                            t_5.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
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

pub static SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_288c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeFloat64ToTaggedWithChangeTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_288c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test,
                >::internal_new_9ac0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeFloat64ToTaggedWithChangeTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeInt32ToTagged

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeInt32ToTagged
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in rt::values_in(kInt32Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_220, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_220,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            220,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_220 = rt::guard(gtest_trace_220);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeInt32ToTagged(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::Int32Constant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        223,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t_9 = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_8, Matcher<f64>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsNumberConstant(t_7.p(), {
                                        MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_8.p(), {
                                            t_9 = BitEq::<f64>(FastI2D(n));
                                            &raw const t_9.base
                                        });
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        224,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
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

pub static SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa51);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeInt32ToTaggedWithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_fa51::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test,
                >::internal_new_971f4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeInt32ToTaggedWithConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeTaggedToFloat64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToFloat64
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_236, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_236,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            236,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_236 = rt::guard(gtest_trace_236);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeTaggedToFloat64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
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
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        240,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"param0".as_ptr(),
                                c"reduction.replacement()".as_ptr(),
                                &raw const param0,
                                &reduction.replacement(),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_6, Message);
                                    rt::temp!(t_8, AssertHelper);
                                    Message::ctor(t_6.p());
                                    let a_7 = t_6.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_8.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        241,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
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

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8ce7_585c4567e0588ce7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToFloat64WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_8ce7_585c4567e0588ce7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test,
                >::internal_new_5bb7d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToFloat64(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsChangeInt32ToFloat64(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), param0);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ceef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToFloat64WithChangeInt32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_ceef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test,
                >::internal_new_72ed9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeInt32ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToFloat64(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeUint32ToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsChangeUint32ToFloat64(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), param0);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac6c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToFloat64WithChangeUint32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_ac6c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test,
                >::internal_new_55a49());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithChangeUint32ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in rt::values_in(kFloat64Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_268, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_268,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            268,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_268 = rt::guard(gtest_trace_268);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeTaggedToFloat64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::NumberConstant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        271,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t_9 = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_8, Matcher<f64>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsFloat64Constant(t_7.p(), {
                                        MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_8.p(), {
                                            t_9 = BitEq::<f64>(n);
                                            &raw const t_9.base
                                        });
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        272,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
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

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cb0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToFloat64WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_6cb0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test,
                >::internal_new_446f9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for nan in rt::values_in(kNaNs.p()) {
            let mut nan_done = false;
            while !nan_done {
                {
                    rt::local!(gtest_trace_278, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_278,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            278,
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
                    let _gtest_trace_278 = rt::guard(gtest_trace_278);
                    while !nan_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeTaggedToFloat64(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::NumberConstant(this as *mut GraphTest, nan),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        281,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                let mut t_9 = rt::room!(BitEqMatcherP<f64>);
                                rt::temp!(t_8, Matcher<f64>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsFloat64Constant(t_7.p(), {
                                        MatcherBaseImpl_BitEqMatcherP_f64::to_Matcher_f64_f64(t_8.p(), {
                                            t_9 = BitEq::<f64>(nan);
                                            &raw const t_9.base
                                        });
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        282,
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
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d68e_0d68e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToFloat64WithNaNConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                277,
            ),
            __Cr_unique_ptr_d68e_0d68e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test,
                >::internal_new_5a2c9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToFloat64WithNaNConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeTaggedToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_293, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_293,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            293,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_293 = rt::guard(gtest_trace_293);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeTaggedToInt32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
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
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        297,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsChangeFloat64ToInt32(t_7.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), param0);
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        298,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6145);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToInt32WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_6145::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test,
                >::internal_new_4b12f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToInt32(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeInt32ToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        308,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_084b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToInt32WithChangeInt32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_084b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test,
                >::internal_new_1afbd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToInt32WithChangeInt32ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ChangeTaggedToUint32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ChangeTaggedToUint32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_319, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_319,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            319,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_319 = rt::guard(gtest_trace_319);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ChangeTaggedToUint32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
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
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        323,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsChangeFloat64ToUint32(t_7.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), param0);
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        324,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_baed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToUint32WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_baed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test,
                >::internal_new_d37b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ChangeTaggedToUint32(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeUint32ToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        334,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"param0".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const param0,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_879d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ChangeTaggedToUint32WithChangeUint32ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                329,
            ),
            unique_ptr_879d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test,
                >::internal_new_99769());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ChangeTaggedToUint32WithChangeUint32ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// TruncateNumberOrOddballToWord32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // TruncateNumberOrOddballToWord32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
            let mut mode_done = false;
            while !mode_done {
                {
                    rt::local!(gtest_trace_344, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_344,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            344,
                            Message::op_shl_CheckForMinusZeroMode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"mode".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                mode,
                            ),
                        );
                    }
                    let _gtest_trace_344 = rt::guard(gtest_trace_344);
                    while !mode_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::TruncateNumberOrOddballToWord32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    GraphTest::graph(this as *mut GraphTest),
                                    SimplifiedOperatorBuilder::ChangeFloat64ToTagged(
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
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        348,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsTruncateFloat64ToWord32(t_7.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), param0);
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        349,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_071b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TruncateTaggedToWord3WithChangeFloat64ToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                342,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                342,
            ),
            unique_ptr_071b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test,
                >::internal_new_57259());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_TruncateTaggedToWord3WithChangeFloat64ToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in rt::values_in(kFloat64Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_354, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_354,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            354,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_354 = rt::guard(gtest_trace_354);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::TruncateNumberOrOddballToWord32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                ),
                                GraphTest::NumberConstant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        357,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_8, Matcher_i32);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsInt32Constant(t_7.p(), {
                                        Matcher_i32::ctor(t_8.p(), DoubleToInt32(n));
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        358,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e399);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TruncateTaggedToWord32WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_e399::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test,
                >::internal_new_d677f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_TruncateTaggedToWord32WithConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for n in rt::values_in(kInt32Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_368, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_368,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            368,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_368 = rt::guard(gtest_trace_368);
                    while !n_done {
                        let r = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::CheckedFloat64ToInt32(
                                    SimplifiedOperatorReducerTest::simplified(
                                        this as *mut SimplifiedOperatorReducerTest,
                                    ),
                                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                                    &FeedbackSource::new(),
                                ),
                                GraphTest::Float64Constant(this as *mut GraphTest, n as f64),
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
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        373,
                                        <basic_string<i8>>::to_string_view({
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
                                rt::temp!(t_8, Matcher_i32);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsInt32Constant(t_7.p(), {
                                        Matcher_i32::ctor(t_8.p(), n);
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        374,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a10);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedFloat64ToInt32WithConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                365,
            ),
            unique_ptr_2a10::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test,
                >::internal_new_0866d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckedFloat64ToInt32WithConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// CheckHeapObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckHeapObject
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
        );
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::CheckHeapObject(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                value,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        388,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckHeapObjectWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_a3f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test,
                >::internal_new_ad036());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let kHeapObjects: [Handle<HeapObject>; 4] = [
            Handle::<HeapObject>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_species_symbol_4b425(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        ];
        for object in rt::values_in(&raw const kHeapObjects) {
            let mut object_done = false;
            while !object_done {
                {
                    rt::local!(gtest_trace_398, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_398,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            398,
                            Message::op_shl_Handle_HeapObject(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<7>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"object".as_ptr() as *const [i8; 7],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                object,
                            ),
                        );
                    }
                    let _gtest_trace_398 = rt::guard(gtest_trace_398);
                    while !object_done {
                        let value = GraphTest::HeapConstantNoHole(this as *mut GraphTest, &raw const object);
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::CheckHeapObject(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                value,
                                effect,
                                control,
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        402,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"reduction.replacement()".as_ptr(),
                                &raw const value,
                                &reduction.replacement(),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_6, Message);
                                    rt::temp!(t_8, AssertHelper);
                                    Message::ctor(t_6.p());
                                    let a_7 = t_6.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_8.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        403,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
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

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckHeapObjectWithHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                392,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                392,
            ),
            unique_ptr_acfc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test,
                >::internal_new_bdbf2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithHeapConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckHeapObject(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
            effect,
            control,
        );
        let value = effect;
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::CheckHeapObject(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                value,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        416,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3dba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckHeapObjectWithCheckHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                407,
            ),
            unique_ptr_3dba::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test,
                >::internal_new_9b33b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckHeapObjectWithCheckHeapObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// CheckSmi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckSmi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(SimplifiedOperatorReducerTest::simplified(
                this as *mut SimplifiedOperatorReducerTest,
            )),
            param0,
        );
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::CheckSmi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        430,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1333);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckSmiWithChangeInt31ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                422,
            ),
            unique_ptr_1333::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test,
                >::internal_new_f05f7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckSmiWithChangeInt31ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let value = GraphTest::NumberConstant(this as *mut GraphTest, 1.0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::CheckSmi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_db73_fdb73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckSmiWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            __Cr_unique_ptr_db73_fdb73::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test,
                >::internal_new_bff16());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckSmiWithNumberConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckSmi(
                SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                &FeedbackSource::new(),
            ),
            param0,
            effect,
            control,
        );
        let value = effect;
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::CheckSmi(
                    SimplifiedOperatorReducerTest::simplified(this as *mut SimplifiedOperatorReducerTest),
                    &FeedbackSource::new(),
                ),
                value,
                effect,
                control,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        452,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"value".as_ptr(),
                c"reduction.replacement()".as_ptr(),
                &raw const value,
                &reduction.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_895f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckSmiWithCheckSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_895f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test>>(
                    TestFactoryImpl::<SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test>::internal_new_25377(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckSmiWithCheckSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// NumberAbs

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // NumberAbs
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in rt::values_in(kFloat64Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_460, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_460,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            460,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_460 = rt::guard(gtest_trace_460);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::NumberAbs(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::NumberConstant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        463,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_8, Matcher<f64>);
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsNumberConstant(t_7.p(), {
                                        <Matcher<f64>>::ctor_f64(t_8.p(), rt::math::fabs(n));
                                        t_8.live()
                                    });
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        464,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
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

pub static SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberAbsWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                459,
            ),
            unique_ptr_d6a6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test,
                >::internal_new_f8f7a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_NumberAbsWithNumberConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// ObjectIsSmi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // ObjectIsSmi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ObjectIsSmi(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeBitToTagged(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsFalseConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e15b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectIsSmiWithChangeBitToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                471,
            ),
            unique_ptr_e15b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test,
                >::internal_new_0336b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeBitToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let param0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let reduction = SimplifiedOperatorReducerTest::Reduce(
            this as *mut SimplifiedOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                SimplifiedOperatorBuilder::ObjectIsSmi(SimplifiedOperatorReducerTest::simplified(
                    this as *mut SimplifiedOperatorReducerTest,
                )),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    GraphTest::graph(this as *mut GraphTest),
                    SimplifiedOperatorBuilder::ChangeInt31ToTaggedSigned(SimplifiedOperatorReducerTest::simplified(
                        this as *mut SimplifiedOperatorReducerTest,
                    )),
                    param0,
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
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
                            __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reduction.Changed()".as_ptr(),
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    GraphTest::IsTrueConstant(t_6.p(), this as *mut GraphTest);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                        487,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_81e2_881e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectIsSmiWithChangeInt31ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            __Cr_unique_ptr_81e2_881e2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test,
                >::internal_new_5d362());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithChangeInt31ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kHeapObjects: [Handle<HeapObject>; 4] = [
            Handle::<HeapObject>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_species_symbol_4b425(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
            Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ) as *mut FactoryBase<Factory>,
            )),
        ];
        for o in rt::values_in(&raw const kHeapObjects) {
            let mut o_done = false;
            while !o_done {
                {
                    rt::local!(gtest_trace_494, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_494,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            494,
                            Message::op_shl_Handle_HeapObject(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"o".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                o,
                            ),
                        );
                    }
                    let _gtest_trace_494 = rt::guard(gtest_trace_494);
                    while !o_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ObjectIsSmi(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::HeapConstantNoHole(this as *mut GraphTest, &raw const o),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        497,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    GraphTest::IsFalseConstant(t_7.p(), this as *mut GraphTest);
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        498,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b1cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectIsSmiWithHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_b1cd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test,
                >::internal_new_6ccd2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithHeapConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for n in rt::values_in(kFloat64Values.p()) {
            let mut n_done = false;
            while !n_done {
                {
                    rt::local!(gtest_trace_503, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_503,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            503,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"n".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                n,
                            ),
                        );
                    }
                    let _gtest_trace_503 = rt::guard(gtest_trace_503);
                    while !n_done {
                        let reduction = SimplifiedOperatorReducerTest::Reduce(
                            this as *mut SimplifiedOperatorReducerTest,
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::ObjectIsSmi(SimplifiedOperatorReducerTest::simplified(
                                    this as *mut SimplifiedOperatorReducerTest,
                                )),
                                GraphTest::NumberConstant(this as *mut GraphTest, n),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(reduction.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 69,
                                            _of: std::marker::PhantomData,
                                        },
                                        506,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"reduction.Changed()".as_ptr(),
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
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    GraphTest::IsBooleanConstant(t_7.p(), this as *mut GraphTest, IsSmiDouble(n));
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"reduction.replacement()".as_ptr(), &reduction.replacement());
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
                                        c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                            .as_ptr(),
                                        507,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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

pub static SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_test_info_() {
    *SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd44);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectIsSmiWithNumberConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_dd44::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test,
                >::internal_new_dfb7b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_ObjectIsSmiWithNumberConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

// -----------------------------------------------------------------------------
// CheckedInt32Add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedInt32Add
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for a in rt::values_in(kInt32Values.p()) {
            let mut a_done = false;
            while !a_done {
                {
                    rt::local!(gtest_trace_519, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_519,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            519,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"a".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                a,
                            ),
                        );
                    }
                    let _gtest_trace_519 = rt::guard(gtest_trace_519);
                    while !a_done {
                        for b in rt::values_in(kInt32Values.p()) {
                            let mut b_done = false;
                            while !b_done {
                                {
                                    rt::local!(gtest_trace_520, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_520,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            520,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"b".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                b,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_520 = rt::guard(gtest_trace_520);
                                    while !b_done {
                                        let add1 = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32Add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            p0,
                                            GraphTest::Int32Constant(this as *mut GraphTest, a),
                                            effect,
                                            control,
                                        );
                                        let add2 = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32Add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::Int32Constant(this as *mut GraphTest, b),
                                            add1,
                                            control,
                                        );
                                        let r = SimplifiedOperatorReducerTest::Reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add2,
                                        );
                                        let mut c: i32 = 0;
                                        let overflow = SignedAddOverflow32(a, b, &raw mut c);
                                        if (a >= 0) == (b >= 0) && !overflow {
                                            {
                                                let mut gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                    expected_result: true,
                                                };
                                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        rt::temp!(t_6, basic_string<i8>);
                                                        rt::temp!(t_5, AssertHelper);
                                                        Message::ctor(t_3.p());
                                                        let a_4 = t_3.live() as *const Message;
                                                        AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 530, <basic_string<i8>>::to_string_view({
                                                            GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_6.live()
                                                        }));
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                    return;
                                                }
                                            }
                                            let new_node = r.replacement();
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_Value_Value(
                                                    &raw mut gtest_ar,
                                                    c"new_node->opcode()".as_ptr(),
                                                    c"IrOpcode::kCheckedInt32Add".as_ptr(),
                                                    &Node::opcode(new_node),
                                                    &IrOpcode::kCheckedInt32Add,
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_7, Message);
                                                        rt::temp!(t_9, AssertHelper);
                                                        Message::ctor(t_7.p());
                                                        let a_8 = t_7.live() as *const Message;
                                                        AssertHelper::ctor(t_9.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 532, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_9.live(), a_8);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(0)".as_ptr(),
                                                    c"p0".as_ptr(),
                                                    &Node::InputAt(new_node, 0),
                                                    &raw const p0,
                                                );
                                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_10, Message);
                                                        rt::temp!(t_12, AssertHelper);
                                                        Message::ctor(t_10.p());
                                                        let a_11 = t_10.live() as *const Message;
                                                        AssertHelper::ctor(t_12.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 533, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_12.live(), a_11);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(t_15, Matcher_i32);
                                                    rt::temp!(t_14, Matcher<*mut Node>);
                                                    rt::temp!(t_13, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_13.p(), {
                                                        IsInt32Constant(t_14.p(), {
                                                            Matcher_i32::ctor(t_15.p(), c);
                                                            t_15.live()
                                                        });
                                                        t_14.live()
                                                    });
                                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_13.live(), c"new_node->InputAt(1)".as_ptr(), &Node::InputAt(new_node, 1));
                                                }
                                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_16, Message);
                                                        rt::temp!(t_18, AssertHelper);
                                                        Message::ctor(t_16.p());
                                                        let a_17 = t_16.live() as *const Message;
                                                        AssertHelper::ctor(t_18.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 534, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_18.live(), a_17);
                                                    }
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(2)".as_ptr(),
                                                    c"effect".as_ptr(),
                                                    &Node::InputAt(new_node, 2),
                                                    &raw const effect,
                                                );
                                                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_19, Message);
                                                        rt::temp!(t_21, AssertHelper);
                                                        Message::ctor(t_19.p());
                                                        let a_20 = t_19.live() as *const Message;
                                                        AssertHelper::ctor(t_21.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 535, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_21.live(), a_20);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                    &raw mut gtest_ar,
                                                    c"new_node->InputAt(3)".as_ptr(),
                                                    c"control".as_ptr(),
                                                    &Node::InputAt(new_node, 3),
                                                    &raw const control,
                                                );
                                                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_22, Message);
                                                        rt::temp!(t_24, AssertHelper);
                                                        Message::ctor(t_22.p());
                                                        let a_23 = t_22.live() as *const Message;
                                                        AssertHelper::ctor(t_24.p(), TestPartResult::kFatalFailure, c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), 536, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_24.live(), a_23);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(
                                                        &Node::uses(add1),
                                                    )),
                                                    expected_result: true,
                                                };
                                                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t_25, Message);
                                                        rt::temp!(t_28, basic_string<i8>);
                                                        rt::temp!(t_27, AssertHelper);
                                                        Message::ctor(t_25.p());
                                                        let a_26 = t_25.live() as *const Message;
                                                        AssertHelper::ctor_string_view(t_27.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 537, <basic_string<i8>>::to_string_view({
                                                            GetBoolAssertionFailureMessage(t_28.p(), &raw const gtest_are_.assertion_result, c"add1->uses().empty()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_28.live()
                                                        }));
                                                        AssertHelper::op_assign(t_27.live(), a_26);
                                                    }
                                                }
                                            }
                                        } else {
                                            {
                                                let mut gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                    expected_result: false,
                                                };
                                                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t_29, Message);
                                                        rt::temp!(t_32, basic_string<i8>);
                                                        rt::temp!(t_31, AssertHelper);
                                                        Message::ctor(t_29.p());
                                                        let a_30 = t_29.live() as *const Message;
                                                        AssertHelper::ctor_string_view(t_31.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 539, <basic_string<i8>>::to_string_view({
                                                            GetBoolAssertionFailureMessage(t_32.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                            t_32.live()
                                                        }));
                                                        AssertHelper::op_assign(t_31.live(), a_30);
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

pub static SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_168c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedInt32AddConsecutivelyWithConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_168c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test>,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test,
                >::internal_new_e88f6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test {
    pub base: SimplifiedOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_vtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test),
    pub SetUp: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test),
    pub TearDown: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test),
    pub TestBody: unsafe fn(*mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test),
    pub Setup: unsafe fn(
        *mut SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_VTABLE: rt::Const<(
    rt::VTable<SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_vtable {
        destroy: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test::dtor,
        delete: |p0| unsafe {
            SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOperatorReducerTest::ctor(this as *mut SimplifiedOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        for a in rt::values_in(kInt32Values.p()) {
            let mut a_done = false;
            while !a_done {
                {
                    rt::local!(gtest_trace_550, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_550,
                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                            550,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"a".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                a,
                            ),
                        );
                    }
                    let _gtest_trace_550 = rt::guard(gtest_trace_550);
                    while !a_done {
                        for b in rt::values_in(kInt32Values.p()) {
                            let mut b_done = false;
                            while !b_done {
                                {
                                    rt::local!(gtest_trace_551, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_551,
                                            c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            551,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"b".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                b,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_551 = rt::guard(gtest_trace_551);
                                    while !b_done {
                                        let add1 = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32Add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            p0,
                                            GraphTest::Int32Constant(this as *mut GraphTest, a),
                                            effect,
                                            control,
                                        );
                                        let add2 = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32Add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::Int32Constant(this as *mut GraphTest, b),
                                            add1,
                                            control,
                                        );
                                        let add3 = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32Add(
                                                SimplifiedOperatorReducerTest::simplified(
                                                    this as *mut SimplifiedOperatorReducerTest,
                                                ),
                                            ),
                                            add1,
                                            GraphTest::Int32Constant(this as *mut GraphTest, b),
                                            effect,
                                            control,
                                        );
                                        // No changed since add1 has other value uses.
                                        let mut r = SimplifiedOperatorReducerTest::Reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                expected_result: false,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, basic_string<i8>);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 561, <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        r = SimplifiedOperatorReducerTest::Reduce(
                                            this as *mut SimplifiedOperatorReducerTest,
                                            add3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                expected_result: false,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_10, basic_string<i8>);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_9.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(), __size_: 69, _of: std::marker::PhantomData }, 563, <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_10.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                        t_10.live()
                                                    }));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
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

pub static SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_test_info_() {
    *SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8561_c8561);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SimplifiedOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedInt32AddConsecutivelyWithConstantsNoChanged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_SimplifiedOperatorReducerTest(),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<SimplifiedOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/simplified-operator-reducer-unittest.cc".as_ptr(),
                546,
            ),
            __Cr_unique_ptr_8561_c8561::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test,
                    >,
                >(TestFactoryImpl::<
                    SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test,
                >::internal_new_7d6a9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SimplifiedOperatorReducerTest_CheckedInt32AddConsecutivelyWithConstantsNoChanged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOperatorReducerTest::dtor(this as *mut SimplifiedOperatorReducerTest);
    }
}
