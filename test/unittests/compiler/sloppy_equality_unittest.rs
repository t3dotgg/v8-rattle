// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/sloppy-equality-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrSloppyEqualityTestSloppyEqualityTestTest, allocator, make_unique};
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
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
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub warmup: VectorStrPairStr,
    pub observer: Ptr<NodeObserver>,
}

impl TestCase {
    #[inline]
    pub unsafe fn destroy(&self) { self.warmup.destroy(); }

    #[inline]
    // DCHECK_NOT_NULL(observer);
    pub unsafe fn new(l: Ptr<i8>, r: Ptr<i8>, observer: Ptr<NodeObserver>) -> Self {
        Self {
            warmup: VectorStrPairStr::from_initializer_list_initializer_list_3(initializer_list::of(&[make_pair::<
                Ptr<Ptr<i8>>,
                Ptr<Ptr<i8>>,
                _,
                _,
                Ptr<i8>,
                Ptr<i8>,
            >(
                l, r
            )])),
            observer,
        }
    }
}

impl rt::Destroy for TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCase) { TestCase::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactory {
    pub zone: Ptr<Zone>,
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { zone } }

    #[inline]
    pub unsafe fn speculative_number_equal(&self, hint: NumberOperationHint) -> Ptr<NodeObserver> {
        self.zone.make_with_args_creation_observer(Ptr::to(&mut SpeculativeNumberEqualClosure { hint })).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpeculativeNumberEqualClosure {
    pub hint: NumberOperationHint,
}

impl SpeculativeNumberEqualClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<Node>) {
        expect_eq!(
            Ptr::to(&mut IrOpcodeValue::SpeculativeNumberEqual),
            Ptr::to(&mut node.opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"IrOpcode::kSpeculativeNumberEqual",
            c"node->opcode()",
            c"../../test/unittests/compiler/sloppy-equality-unittest.cc",
            31
        );
        expect_eq_2!(
            self.hint.p(),
            Ptr::to(&mut number_operation_hint_of(node.op())),
            NumberOperationHint,
            NumberOperationHint,
            c"hint",
            c"NumberOperationHintOf(node->op())",
            c"../../test/unittests/compiler/sloppy-equality-unittest.cc",
            32
        );
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn js_equal(&self, p1: CompareOperationHint) -> Ptr<NodeObserver> {
        self.zone.make_with_args_creation_observer(Ptr::to(&mut JSEqualClosure { _empty: 0 })).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSEqualClosure {
    pub _empty: u8,
}

impl JSEqualClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<Node>) {
        expect_eq!(
            Ptr::to(&mut IrOpcodeValue::JSEqual),
            Ptr::to(&mut node.opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"IrOpcode::kJSEqual",
            c"node->opcode()",
            c"../../test/unittests/compiler/sloppy-equality-unittest.cc",
            38
        );
        // TODO(paolosev): compare hint
    }
}

impl TestSloppyEqualityFactory {
    #[inline]
    pub unsafe fn operator_change(&self, created_op: IrOpcodeValue, modified_op: IrOpcodeValue) -> Ptr<NodeObserver> {
        self.zone
            .make_with_args_modification_observer(
                Ptr::to(&mut TestSloppyEqualityFactoryOperatorChangeClosure { created_op }),
                Ptr::to(&mut TestSloppyEqualityFactoryOperatorChangeClosure_2 { modified_op }),
            )
            .cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactoryOperatorChangeClosure {
    pub created_op: IrOpcodeValue,
}

impl TestSloppyEqualityFactoryOperatorChangeClosure {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<Node>) {
        expect_eq_2!(
            self.created_op.p(),
            Ptr::to(&mut node.opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"created_op",
            c"node->opcode()",
            c"../../test/unittests/compiler/sloppy-equality-unittest.cc",
            47
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSloppyEqualityFactoryOperatorChangeClosure_2 {
    pub modified_op: IrOpcodeValue,
}

impl TestSloppyEqualityFactoryOperatorChangeClosure_2 {
    #[inline]
    pub unsafe fn call(&self, node: Ptr<Node>, old_state: Ptr<ObservableNodeState>) -> NodeObserverObservation {
        if old_state.opcode() as i32 != node.opcode() as i32 {
            expect_eq!(
                self.modified_op.p(),
                Ptr::to(&mut node.opcode()),
                IrOpcodeValue,
                IrOpcodeValue,
                c"modified_op",
                c"node->opcode()",
                c"../../test/unittests/compiler/sloppy-equality-unittest.cc",
                52
            );
            return NodeObserverObservation::Stop;
        }
        NodeObserverObservation::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyEqualityTestSloppyEqualityTestTest {
    pub base: TestWithContextAndZone,
}

rt::derives!(SloppyEqualityTestSloppyEqualityTestTest, base: TestWithContextAndZone);

impl SloppyEqualityTestSloppyEqualityTestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let f = TestSloppyEqualityFactory::new(self.zone());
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
        *cases.cast::<TestCase>().m() =
            TestCase::new(c"3".p(), c"8".p(), f.speculative_number_equal(NumberOperationHint::SignedSmall));
        *cases.cast::<TestCase>().add(1).m() =
            TestCase::new(c"3".p(), c"\"abc\"".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(2).m() =
            TestCase::new(c"3.14".p(), c"3".p(), f.speculative_number_equal(NumberOperationHint::Number));
        *cases.cast::<TestCase>().add(3).m() =
            TestCase::new(c"3.14".p(), c"\"abc\"".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(4).m() =
            TestCase::new(c"\"abc\"".p(), c"3".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(5).m() =
            TestCase::new(c"\"abc\"".p(), c"null".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(6).m() =
            TestCase::new(c"\"abc\"".p(), c"undefined".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(7).m() =
            TestCase::new(c"\"abc\"".p(), c"true".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(8).m() =
            TestCase::new(c"\"abc\"".p(), c"\"xy\"".p(), f.js_equal(CompareOperationHint::InternalizedString));
        *cases.cast::<TestCase>().add(9).m() =
            TestCase::new(c"true".p(), c"\"abc\"".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(10).m() =
            TestCase::new(c"undefined".p(), c"null".p(), f.js_equal(CompareOperationHint::ReceiverOrNullOrUndefined));
        *cases.cast::<TestCase>().add(11).m() = TestCase::new(
            c"undefined".p(),
            c"undefined".p(),
            f.js_equal(CompareOperationHint::ReceiverOrNullOrUndefined),
        );
        *cases.cast::<TestCase>().add(12).m() =
            TestCase::new(c"undefined".p(), c"\"abc\"".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(13).m() =
            TestCase::new(c"{}".p(), c"3".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(14).m() =
            TestCase::new(c"{}".p(), c"null".p(), f.js_equal(CompareOperationHint::ReceiverOrNullOrUndefined));
        *cases.cast::<TestCase>().add(15).m() =
            TestCase::new(c"{}".p(), c"undefined".p(), f.js_equal(CompareOperationHint::ReceiverOrNullOrUndefined));
        *cases.cast::<TestCase>().add(16).m() =
            TestCase::new(c"{}".p(), c"true".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(17).m() =
            TestCase::new(c"{}".p(), c"\"abc\"".p(), f.js_equal(CompareOperationHint::Any));
        *cases.cast::<TestCase>().add(18).m() = TestCase::new(
            c"3.14".p(),
            c"3".p(),
            f.operator_change(IrOpcodeValue::SpeculativeNumberEqual, IrOpcodeValue::Float64Equal),
        );
        let _cases = rt::guard(cases);
        for c in rt::each_in(cases) {
            rt::object!(src = ostringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(src.cast(), c"function test(a, b) {\n".p()),
                        c"  return %ObserveNode(a == b);\n".p(),
                    ),
                    c"}\n".p(),
                ),
                c"%PrepareFunctionForOptimization(test);\n".p(),
            );
            for args in rt::each(c.warmup.begin().__i, c.warmup.end().__i) {
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(print_str(src.cast(), c"test(".p()), args.first),
                                                    c", ".p(),
                                                ),
                                                args.second,
                                            ),
                                            c");\n".p(),
                                        ),
                                        c"%OptimizeFunctionOnNextCall(test);".p(),
                                    ),
                                    c"test(".p(),
                                ),
                                args.first,
                            ),
                            c", ".p(),
                        ),
                        args.second,
                    ),
                    c");\n".p(),
                );
            }
            let _scope = rt::scoped(ObserveNodeScope::new(TestWithIsolate::i_isolate(self), c.observer));
            rt::object!(string, t = src.str());
            TestWithIsolate::try_run_js(self, t.c_str());
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SloppyEqualityTest".p(), rt::zeroed!(allocator<i8>))).0), c"SloppyEqualityTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_test_with_context_and_zone(), SuiteApiResolver::<TestWithContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".p(), 63), SuiteApiResolver::<TestWithContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/sloppy-equality-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSloppyEqualityTestSloppyEqualityTestTest>(TestFactoryImpl::<SloppyEqualityTestSloppyEqualityTestTest>::new_sloppy_equality_test_sloppy_equality_test_test())).0).release().cast())
    };
}

impl SloppyEqualityTestSloppyEqualityTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SLOPPY_EQUALITY_TEST_SLOPPY_EQUALITY_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: SloppyEqualityTestSloppyEqualityTestTestVtable {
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
