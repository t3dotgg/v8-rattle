// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/sloppy-equality-unittest.cc

use crate::lib::algorithm::CallWithContext;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrSloppyEqualityTestSloppyEqualityTestTest, allocator, make_unique};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::type_traits::CallWithArgs;
use crate::lib::utility::make_pair;
use crate::lib::vector::VectorStrPairStr;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::{NumberOperationHint, number_operation_hint_of};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::type_hints::CompareOperationHint;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::ObserveNodeScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithContextAndZone, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub warmup: VectorStrPairStr,
    pub observer: *mut NodeObserver,
}

impl TestCase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStrPairStr::destroy(&raw mut (*this).warmup); }

    #[inline]
    pub unsafe fn new(l: *const i8, r: *const i8, observer: *mut NodeObserver) -> Self {
        Self {
            warmup: VectorStrPairStr::from_initializer_list_initializer_list_4(initializer_list::of(&[make_pair::<
                *const i8,
                *const i8,
            >(
                l, r
            )])),
            observer,
        }
    }
}

impl rt::Destroy for TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCase) { TestCase::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory {
    pub zone: *mut Zone,
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone } }

    #[inline]
    pub unsafe fn speculative_number_equal(this: *mut Self, hint: NumberOperationHint) -> *mut NodeObserver {
        Zone::make_with_args_creation_observer::<SpeculativeNumberEqualClosure>(
            (*this).zone,
            &mut SpeculativeNumberEqualClosure { hint },
        ) as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpeculativeNumberEqualClosure {
    pub hint: NumberOperationHint,
}

impl SpeculativeNumberEqualClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                &raw mut gtest_ar,
                c"IrOpcode::kSpeculativeNumberEqual".as_ptr(),
                c"node->opcode()".as_ptr(),
                &IrOpcodeValue::SpeculativeNumberEqual,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<NumberOperationHint, NumberOperationHint>(
                &raw mut gtest_ar,
                c"hint".as_ptr(),
                c"NumberOperationHintOf(node->op())".as_ptr(),
                &raw const (*this).hint,
                &number_operation_hint_of(Node::op(node)),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn js_equal(this: *mut Self, p1: CompareOperationHint) -> *mut NodeObserver {
        Zone::make_with_args_creation_observer::<JSEqualClosure>((*this).zone, &mut JSEqualClosure { _empty: 0 })
            as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSEqualClosure {
    pub _empty: u8,
}

impl JSEqualClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                &raw mut gtest_ar,
                c"IrOpcode::kJSEqual".as_ptr(),
                c"node->opcode()".as_ptr(),
                &IrOpcodeValue::JSEqual,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // TODO(paolosev): compare hint
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn operator_change(
        this: *mut Self,
        created_op: IrOpcodeValue,
        modified_op: IrOpcodeValue,
    ) -> *mut NodeObserver {
        Zone::make_with_args_modification_observer(
            (*this).zone,
            &mut TestSloppyEqualityFactoryOperatorChangeClosure { created_op },
            &mut TestSloppyEqualityFactoryOperatorChangeClosure_2 { modified_op },
        ) as *mut NodeObserver
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactoryOperatorChangeClosure {
    pub created_op: IrOpcodeValue,
}

impl TestSloppyEqualityFactoryOperatorChangeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                &raw mut gtest_ar,
                c"created_op".as_ptr(),
                c"node->opcode()".as_ptr(),
                &raw const (*this).created_op,
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactoryOperatorChangeClosure_2 {
    pub modified_op: IrOpcodeValue,
}

impl TestSloppyEqualityFactoryOperatorChangeClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        if ObservableNodeState::opcode(old_state) as i32 != Node::opcode(node) as i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                    &raw mut gtest_ar,
                    c"modified_op".as_ptr(),
                    c"node->opcode()".as_ptr(),
                    &raw const (*this).modified_op,
                    &Node::opcode(node),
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
                            c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            return NodeObserverObservation::Stop;
        }
        NodeObserverObservation::Continue
    }
}

rt::forward!(SpeculativeNumberEqualClosure as CallWithArgs<*const Node, ()>: call(this: *const Self, node: *const Node) = Self::call);
rt::forward!(JSEqualClosure as CallWithArgs<*const Node, ()>: call(this: *const Self, node: *const Node) = Self::call);
rt::forward!(TestSloppyEqualityFactoryOperatorChangeClosure as CallWithArgs<*const Node, ()>: call(this: *const Self, node: *const Node) = Self::call);
rt::forward!(TestSloppyEqualityFactoryOperatorChangeClosure_2 as CallWithContext<*const Node, *const ObservableNodeState, NodeObserverObservation>: call(this: *const Self, node: *const Node, old_state: *const ObservableNodeState) -> NodeObserverObservation = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTestSloppyEqualityTestTest {
    pub base: TestWithContextAndZone,
}

impl SloppyEqualityTestSloppyEqualityTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let mut f = TestSloppyEqualityFactory::new(TestWithContextAndZone::zone(this as *mut TestWithContextAndZone));
        // TODO(nicohartmann@, v8:5660): Collect more precise feedback for some useful
        // cases.
        // {"3", "null",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"3", "undefined",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"3", "true",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "null",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "undefined",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"3.14", "true",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"true", "3",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"true", "null",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"true", "undefined",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"true", "true",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"undefined", "3",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        // {"undefined", "true",
        // f.speculative_number_equal(NumberOperationHint::kNumberOrOddball)},
        rt::local!(cases, [TestCase; 19]);
        *(cases as *mut TestCase) = TestCase::new(
            c"3".as_ptr(),
            c"8".as_ptr(),
            TestSloppyEqualityFactory::speculative_number_equal(&raw mut f, NumberOperationHint::SignedSmall),
        );
        *(cases as *mut TestCase).add(1) = TestCase::new(
            c"3".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(2) = TestCase::new(
            c"3.14".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::speculative_number_equal(&raw mut f, NumberOperationHint::Number),
        );
        *(cases as *mut TestCase).add(3) = TestCase::new(
            c"3.14".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(4) = TestCase::new(
            c"\"abc\"".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(5) = TestCase::new(
            c"\"abc\"".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(6) = TestCase::new(
            c"\"abc\"".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(7) = TestCase::new(
            c"\"abc\"".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(8) = TestCase::new(
            c"\"abc\"".as_ptr(),
            c"\"xy\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::InternalizedString),
        );
        *(cases as *mut TestCase).add(9) = TestCase::new(
            c"true".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(10) = TestCase::new(
            c"undefined".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        *(cases as *mut TestCase).add(11) = TestCase::new(
            c"undefined".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        *(cases as *mut TestCase).add(12) = TestCase::new(
            c"undefined".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(13) = TestCase::new(
            c"{}".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(14) = TestCase::new(
            c"{}".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        *(cases as *mut TestCase).add(15) = TestCase::new(
            c"{}".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        *(cases as *mut TestCase).add(16) = TestCase::new(
            c"{}".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(17) = TestCase::new(
            c"{}".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        *(cases as *mut TestCase).add(18) = TestCase::new(
            c"3.14".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::operator_change(
                &raw mut f,
                IrOpcodeValue::SpeculativeNumberEqual,
                IrOpcodeValue::Float64Equal,
            ),
        );
        let _cases = rt::guard(cases);
        for c in rt::each_in(cases) {
            rt::object!(src = ostringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(src as *mut ostream, c"function test(a, b) {\n".as_ptr()),
                        c"  return %ObserveNode(a == b);\n".as_ptr(),
                    ),
                    c"}\n".as_ptr(),
                ),
                c"%PrepareFunctionForOptimization(test);\n".as_ptr(),
            );
            for args in rt::each(
                VectorStrPairStr::begin(&raw const (*c).warmup).__i,
                VectorStrPairStr::end(&raw const (*c).warmup).__i,
            ) {
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(src as *mut ostream, c"test(".as_ptr()),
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
                    rt::temp!(t, string);
                    ostringstream::str(t.p(), src);
                    TestWithIsolate::try_run_js(this as *mut TestWithIsolate, string::c_str(t.live()));
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SloppyEqualityTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SloppyEqualityTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 63)).0, get_type_id_test_with_context_and_zone(), SuiteApiResolver::<TestWithContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(), 63), SuiteApiResolver::<TestWithContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(), 63), UniquePtrSloppyEqualityTestSloppyEqualityTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SloppyEqualityTestSloppyEqualityTestTest>, UniquePtrSloppyEqualityTestSloppyEqualityTestTest>(TestFactoryImpl::<SloppyEqualityTestSloppyEqualityTestTest>::new_sloppy_equality_test_sloppy_equality_test_test())).0) as *mut TestFactoryBase)
    };
}

impl SloppyEqualityTestSloppyEqualityTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContextAndZone::construct(this as *mut TestWithContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(SLOPPY_EQUALITY_TEST_SLOPPY_EQUALITY_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithContextAndZone::destroy(this as *mut TestWithContextAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTestSloppyEqualityTestTestVtable {
    pub destroy: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest),
    pub delete: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest),
    pub set_up: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest),
    pub tear_down: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest),
    pub test_body: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest),
    pub setup: unsafe fn(*mut SloppyEqualityTestSloppyEqualityTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOPPY_EQUALITY_TEST_SLOPPY_EQUALITY_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<SloppyEqualityTestSloppyEqualityTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyEqualityTestSloppyEqualityTestTestVtable {
        destroy: SloppyEqualityTestSloppyEqualityTestTest::destroy,
        delete: |p0| unsafe {
            SloppyEqualityTestSloppyEqualityTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SloppyEqualityTestSloppyEqualityTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
