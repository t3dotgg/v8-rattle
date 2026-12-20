// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/sloppy-equality-unittest.cc

use crate::experimental::redline::core_::tunable;
use crate::lib::initializer_list::InitializerListStrPair;
use crate::lib::memory::{UniquePtrSloppyEqualityTestSloppyEqualityTestTest, allocator, make_unique};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::VectorStrPairAllocatorStr;
use crate::src::builtins::builtins_array_gen::Call;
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
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithContext,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub warmup: VectorStrPairAllocatorStr,
    pub observer: *mut NodeObserver,
}

impl TestCase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStrPairAllocatorStr::destroy(&raw mut (*this).warmup); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, l: *const i8, r: *const i8, observer: *mut NodeObserver) {
        VectorStrPairAllocatorStr::construct_from_initializer_list_initializer_list_3(
            &raw mut (*this).warmup,
            InitializerListStrPair {
                __begin: &[make_pair::<*const i8, *const i8>(l, r)] as *const [pair<*const i8, *const i8>; 1]
                    as *const pair<*const i8, *const i8>,
                __size: 1,
            },
        );
        (*this).observer = observer;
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

impl Call<*const Node, ()> for SpeculativeNumberEqualClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *const Node) { SpeculativeNumberEqualClosure::call(this, node) }
}

impl Call<*const Node, ()> for JSEqualClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *const Node) { JSEqualClosure::call(this, node) }
}

impl Call<*const Node, ()> for TestSloppyEqualityFactoryOperatorChangeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *const Node) {
        TestSloppyEqualityFactoryOperatorChangeClosure::call(this, node)
    }
}

impl tunable::Call<*const Node, *const ObservableNodeState, NodeObserverObservation>
    for TestSloppyEqualityFactoryOperatorChangeClosure_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        TestSloppyEqualityFactoryOperatorChangeClosure_2::call(this, node, old_state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTestSloppyEqualityTestTest {
    pub base: WithZoneMixinTestWithContext,
}

impl SloppyEqualityTestSloppyEqualityTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let mut f = TestSloppyEqualityFactory::new(WithZoneMixinTestWithContext::zone(
            this as *mut WithZoneMixinTestWithContext,
        ));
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
        TestCase::construct(
            cases as *mut TestCase,
            c"3".as_ptr(),
            c"8".as_ptr(),
            TestSloppyEqualityFactory::speculative_number_equal(&raw mut f, NumberOperationHint::SignedSmall),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(1),
            c"3".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(2),
            c"3.14".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::speculative_number_equal(&raw mut f, NumberOperationHint::Number),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(3),
            c"3.14".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(4),
            c"\"abc\"".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(5),
            c"\"abc\"".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(6),
            c"\"abc\"".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(7),
            c"\"abc\"".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(8),
            c"\"abc\"".as_ptr(),
            c"\"xy\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::InternalizedString),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(9),
            c"true".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(10),
            c"undefined".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(11),
            c"undefined".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(12),
            c"undefined".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(13),
            c"{}".as_ptr(),
            c"3".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(14),
            c"{}".as_ptr(),
            c"null".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(15),
            c"{}".as_ptr(),
            c"undefined".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(16),
            c"{}".as_ptr(),
            c"true".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(17),
            c"{}".as_ptr(),
            c"\"abc\"".as_ptr(),
            TestSloppyEqualityFactory::js_equal(&raw mut f, CompareOperationHint::Any),
        );
        TestCase::construct(
            (cases as *mut TestCase).add(18),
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
            rt::object!(src = basic_ostringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(src as *mut basic_ostream, c"function test(a, b) {\n".as_ptr()),
                        c"  return %ObserveNode(a == b);\n".as_ptr(),
                    ),
                    c"}\n".as_ptr(),
                ),
                c"%PrepareFunctionForOptimization(test);\n".as_ptr(),
            );
            for args in rt::each(
                VectorStrPairAllocatorStr::begin_const(&raw const (*c).warmup).__i,
                VectorStrPairAllocatorStr::end_const(&raw const (*c).warmup).__i,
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
                                                        print_str(src as *mut basic_ostream, c"test(".as_ptr()),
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
                let _scope =
                    rt::scoped(
                        ObserveNodeScope::new(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            (*c).observer,
                        ),
                    );
                {
                    rt::temp!(t, basic_string<i8>);
                    basic_ostringstream::str(t.p(), src);
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, <basic_string<i8>>::c_str(t.live()));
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
        rt::temp!(t_4, UniquePtrSloppyEqualityTestSloppyEqualityTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SloppyEqualityTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SloppyEqualityTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/sloppy-equality-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrSloppyEqualityTestSloppyEqualityTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SloppyEqualityTestSloppyEqualityTestTest>>(TestFactoryImplVtable::<SloppyEqualityTestSloppyEqualityTestTest>::new_sloppy_equality_test_sloppy_equality_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyEqualityTestSloppyEqualityTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithContext::construct(this as *mut WithZoneMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SLOPPY_EQUALITY_TEST_SLOPPY_EQUALITY_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithContext::destroy(this as *mut WithZoneMixinTestWithContext);
    }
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
