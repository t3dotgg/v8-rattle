// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/sloppy-equality-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_e106};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::vector_pair_const_i8_ptr_const_i8_ptr;
use crate::lib::initializer_list::initializer_list_pair_const_i8_ptr_const_i8_ptr;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::simplified_operator::{NumberOperationHint, NumberOperationHintOf, number_operation_hint};
use crate::src::flags::flags::v8_flags;
use crate::src::objects::type_hints::{CompareOperationHint, compare_operation_hint};
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::ObserveNodeScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContextAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContextAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub warmup: vector_pair_const_i8_ptr_const_i8_ptr,
    pub observer: *mut NodeObserver,
}

impl rt::Destroy for TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCase) { TestCase::dtor(this) }
}

impl TestCase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_const_i8_ptr_const_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).warmup);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, l: *const i8, r: *const i8, observer: *mut NodeObserver) {
        vector_pair_const_i8_ptr_const_i8_ptr::__Cr_ctor_T_9a63f(
            &raw mut (*this).warmup,
            initializer_list_pair_const_i8_ptr_const_i8_ptr {
                __begin_: &[__Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(l, r)]
                    as *const [pair<*const i8, *const i8>; 1]
                    as *const pair<*const i8, *const i8>,
                __size_: 1,
            },
        );
        (*this).observer = observer;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory {
    pub zone_: *mut Zone,
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }

    #[inline]
    pub unsafe fn SpeculativeNumberEqual(this: *mut Self, hint: NumberOperationHint) -> *mut NodeObserver {
        Zone::internal_New_CreationObserver_Lambda_Lambda_ref_102_8c86f(
            (*this).zone_,
            &mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda { hint },
        ) as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda {
    pub hint: NumberOperationHint,
}

impl TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_Value(
                &raw mut gtest_ar,
                c"IrOpcode::kSpeculativeNumberEqual".as_ptr(),
                c"node->opcode()".as_ptr(),
                &IrOpcode::kSpeculativeNumberEqual,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1264(
                &raw mut gtest_ar,
                c"hint".as_ptr(),
                c"NumberOperationHintOf(node->op())".as_ptr(),
                &raw const (*this).hint,
                &NumberOperationHintOf(Node::op(node)),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn JSEqual(this: *mut Self, p1: CompareOperationHint) -> *mut NodeObserver {
        Zone::internal_New_CreationObserver_Lambda_Lambda_ref_102_acc3e(
            (*this).zone_,
            &mut TestSloppyEqualityFactory_JSEqual_Lambda { _empty: 0 },
        ) as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory_JSEqual_Lambda {
    pub _empty: u8,
}

impl TestSloppyEqualityFactory_JSEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_Value(
                &raw mut gtest_ar,
                c"IrOpcode::kJSEqual".as_ptr(),
                c"node->opcode()".as_ptr(),
                &IrOpcode::kJSEqual,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // TODO(paolosev): compare hint
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn OperatorChange(
        this: *mut Self,
        created_op: IrOpcode_Value,
        modified_op: IrOpcode_Value,
    ) -> *mut NodeObserver {
        Zone::New_fc2a(
            (*this).zone_,
            &mut TestSloppyEqualityFactory_OperatorChange_Lambda_46 { created_op },
            &mut TestSloppyEqualityFactory_OperatorChange_Lambda_49 { modified_op },
        ) as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory_OperatorChange_Lambda_46 {
    pub created_op: IrOpcode_Value,
}

impl TestSloppyEqualityFactory_OperatorChange_Lambda_46 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_Value(
                &raw mut gtest_ar,
                c"created_op".as_ptr(),
                c"node->opcode()".as_ptr(),
                &raw const (*this).created_op,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory_OperatorChange_Lambda_49 {
    pub modified_op: IrOpcode_Value,
}

impl TestSloppyEqualityFactory_OperatorChange_Lambda_49 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        if ObservableNodeState::opcode(old_state) as i32 != Node::opcode(node) as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Value_Value(
                    &raw mut gtest_ar,
                    c"modified_op".as_ptr(),
                    c"node->opcode()".as_ptr(),
                    &raw const (*this).modified_op,
                    &Node::opcode(node),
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
                            c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            return node_observer_observation::kStop;
        }
        node_observer_observation::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTest_SloppyEqualityTest_Test {
    pub base: WithZoneMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTest_SloppyEqualityTest_Test_vtable {
    pub destroy: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test),
    pub delete: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test),
    pub SetUp: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test),
    pub TearDown: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test),
    pub TestBody: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test),
    pub Setup: unsafe fn(*mut SloppyEqualityTest_SloppyEqualityTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SloppyEqualityTest_SloppyEqualityTest_Test_VTABLE: rt::Const<(
    rt::VTable<SloppyEqualityTest_SloppyEqualityTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyEqualityTest_SloppyEqualityTest_Test_vtable {
        destroy: SloppyEqualityTest_SloppyEqualityTest_Test::dtor,
        delete: |p0| unsafe {
            SloppyEqualityTest_SloppyEqualityTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SloppyEqualityTest_SloppyEqualityTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SloppyEqualityTest_SloppyEqualityTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_b9332(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SloppyEqualityTest_SloppyEqualityTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        let mut f = TestSloppyEqualityFactory::new(WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        ));
        // TODO(nicohartmann@, v8:5660): Collect more precise feedback for some useful
        // cases.
        // {"3", "null",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"3", "undefined",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"3", "true",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "null",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "undefined",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "true",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"true", "3",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"true", "null",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"true", "undefined",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"true", "true",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"undefined", "3",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        // {"undefined", "true",
        // f.SpeculativeNumberEqual(NumberOperationHint::kNumberOrOddball)},
        rt::local!(cases, [TestCase; 19]);
        TestCase::ctor(
            cases as *mut TestCase,
            c"3".as_ptr(),
            c"8".as_ptr(),
            TestSloppyEqualityFactory::SpeculativeNumberEqual(&raw mut f, number_operation_hint::kSignedSmall),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(1),
            c"3".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(2),
            c"3.14".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::SpeculativeNumberEqual(&raw mut f, number_operation_hint::kNumber),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(3),
            c"3.14".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(4),
            c"\"abc\"".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(5),
            c"\"abc\"".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(6),
            c"\"abc\"".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(7),
            c"\"abc\"".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(8),
            c"\"abc\"".as_ptr(),
            c"\"xy\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kInternalizedString),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(9),
            c"true".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(10),
            c"undefined".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kReceiverOrNullOrUndefined),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(11),
            c"undefined".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kReceiverOrNullOrUndefined),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(12),
            c"undefined".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(13),
            c"{}".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(14),
            c"{}".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kReceiverOrNullOrUndefined),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(15),
            c"{}".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kReceiverOrNullOrUndefined),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(16),
            c"{}".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(17),
            c"{}".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::JSEqual(&raw mut f, compare_operation_hint::kAny),
        );
        TestCase::ctor(
            (cases as *mut TestCase).add(18),
            c"3.14".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::OperatorChange(
                &raw mut f,
                IrOpcode::kSpeculativeNumberEqual,
                IrOpcode::kFloat64Equal,
            ),
        );
        let _cases = rt::guard(cases);
        for c in rt::each_in(cases) {
            rt::local!(src, ostringstream);
            ostringstream::ctor(src);
            let _src = rt::guard(src);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(src as *mut ostream, c"function test(a, b) {\n".as_ptr()),
                        c"  return %ObserveNode(a == b);\n".as_ptr(),
                    ),
                    c"}\n".as_ptr(),
                ),
                c"%PrepareFunctionForOptimization(test);\n".as_ptr(),
            );
            for args in rt::each(
                vector_pair_const_i8_ptr_const_i8_ptr::begin_const(&raw const (*c).warmup).__i_,
                vector_pair_const_i8_ptr_const_i8_ptr::end_const(&raw const (*c).warmup).__i_,
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            src as *mut ostream,
                                                            c"test(".as_ptr(),
                                                        ),
                                                        (*args).first,
                                                    ),
                                                    c", ".as_ptr(),
                                                ),
                                                (*args).second,
                                            ),
                                            c");\n".as_ptr(),
                                        ),
                                        c"%OptimizeFunctionOnNextCall(test);".as_ptr(),
                                    ),
                                    c"test(".as_ptr(),
                                ),
                                (*args).first,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*args).second,
                    ),
                    c");\n".as_ptr(),
                );
            }
            {
                let _scope = rt::scoped(ObserveNodeScope::new(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    (*c).observer,
                ));
                {
                    rt::temp!(t_1, basic_string<i8>);
                    ostringstream::str__const(t_1.p(), src);
                    TestWithIsolate::TryRunJS(
                        this as *mut TestWithIsolate,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
                    );
                }
            }
        }
    }
}

pub static SloppyEqualityTest_SloppyEqualityTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SloppyEqualityTest_SloppyEqualityTest_Test_test_info_() {
    *SloppyEqualityTest_SloppyEqualityTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e106);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SloppyEqualityTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SloppyEqualityTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_TestWithContextAndZone(),
            SuiteApiResolver_TestWithContextAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver_TestWithContextAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_e106::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SloppyEqualityTest_SloppyEqualityTest_Test>>(
                    TestFactoryImpl::<SloppyEqualityTest_SloppyEqualityTest_Test>::internal_new_5bb40(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyEqualityTest_SloppyEqualityTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_1aaf9(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
